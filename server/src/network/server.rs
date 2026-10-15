// use std::fs::read;
use std::io::{BufRead, BufReader, Error, Write};
use std::result::Result;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::sync::mpsc;

// use serde::de::value::Error;

use shared::protocol::{CommandResult};

use crate::game::config_loader::load_world_config;
use crate::game::struct_world_config::WorldConfig;
use crate::game::struct_world_data::{WorldData};
use crate::network::struct_client_connections::{ClientConnections};
use crate::protocol::struct_commands::CommandType;
use crate::protocol::decoder::{decode};

pub fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data:Arc<Mutex<WorldData>> = Arc::new(Mutex::new(WorldData::new(world_config)));
    println!("Server started");

    // plus tard mettre l'adress dans un .env pour la modifier
    let listener = TcpListener::bind("0.0.0.0:4242")?;
    // let file = File::create("logs.json");
    // let logs = Vect::new();
    let client_connections = Arc::new(Mutex::new(ClientConnections::new()));
    for result in listener.incoming() {
        match result {
            Ok(stream) => {
                let world = Arc::clone(&world_data);
                let connections = Arc::clone(&client_connections);

                thread::spawn(move || {
                    if let Err(error) = handle_connection(stream, world, connections) {
                        eprintln!("Client handler error: {error}");
                    }
                });
            }
            Err(error) => {
                eprintln!("Connection error: {error}");
            }
        }
    }
    Ok(())
}

pub fn handle_connection(stream: TcpStream, world_data: Arc<Mutex<WorldData>>, client_connections: Arc<Mutex<ClientConnections>>) -> std::io::Result<()> {
    let address = stream.peer_addr()?;
    println!("Client connected: {:?}", address);
    // transmitter and receiver
    let (tx, rx) = mpsc::channel::<String>();
    // writer stream
    let mut writer_stream = stream.try_clone()?;

    thread::spawn(move || {
        while let Ok(message) = rx.recv() {
            if let Err(error) = writer_stream.write_all(message.as_bytes()) {
                eprintln!("Write error: {error}");
                break;
            }
        }
    });
    tx.send("Ok hello proto=1\n".to_string())
        .map_err(|error| {
            std::io::Error::other(error.to_string())
        })?;
    let reader_stream = stream.try_clone()?;
    let reader = BufReader::new(reader_stream);
    let mut username: String = "".to_string();
    let mut is_connect: bool = false;

    for line in reader.lines() {
        let line = line?;

        let mut command = match decode(&line) {
            Ok(command) => command,
            Err(error) => {
                eprintln!("Invalid command from {address}: {error:?}");
                continue;
            }
        };
        if username != "" {
            command.username = username.clone();
        }
        if !(command.command_type == CommandType::Connect)
            && !is_connect {
                let _ = tx.send(format!("Connect before use cmd {:#?}\n", command.command_type));
                continue;
            }
        if command.command_type == CommandType::Connect
            && is_connect {
                let result = CommandResult::Err(format!("You are already connected as {:#?}", username));
                let connections = client_connections
                .lock()
                .map_err(|_| Error::other("Error mutex connections"))?;
                let _ = connections.send_message(&username.clone(), result);
                continue;
            }

        let result = {
            let mut world = world_data.lock().map_err(|_| {
                std::io::Error::other("Error mutex world")
            })?;
            world.handle_command(&mut command)
        };
        if [CommandType::Connect, CommandType::Quit].contains(&command.command_type) {
            if matches!(result, CommandResult::Ok(_)) {
                let mut connection = client_connections
                .lock()
                .map_err(|_| Error::other("Error mutex connection".to_string()))?;
                let _ = connection.handle_command(command.clone(), &mut is_connect, tx.clone(), &mut username);
            }

        }
        let to_send = result.create_serv_message();
        let mut message = serde_json::to_string(&to_send)?;
        message.push('\n');
        let _ = tx.send(message);
    }

    // if let Some(ref name) = username {
    let mut connections = client_connections.lock().map_err(|_| {
        std::io::Error::other("Error mutex connections")
    })?;
    connections.remove(username.clone());
    let mut world = world_data.lock().map_err(|_| {
        std::io::Error::other("Error mutex world")
    })?;
    world.remove_player(username.clone());
    // }
    println!("Client disconnected");

    Ok(())
}
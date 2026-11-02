// use std::fs::read;
use std::io::{BufRead, BufReader, Error, Write};
use std::net::{TcpListener, TcpStream};
use std::result::Result;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

// use serde::de::value::Error;

use crate::game::config_loader::load_world_config;
use crate::game::struct_world_config::WorldConfig;
use crate::game::struct_world_data::WorldData;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::decoder::decode;
use crate::protocol::encoder::encode_result;
use crate::protocol::struct_commands::CommandType;
use shared::protocol::{CommandResult, CommandValue, ServerEvent};

pub fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data: Arc<Mutex<WorldData>> = Arc::new(Mutex::new(WorldData::new(world_config)));
    println!("Server started");

    // plus tard mettre l'adress dans un .env pour la modifier
    let listener = TcpListener::bind("0.0.0.0:4241")?;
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

pub fn handle_connection(
    stream: TcpStream,
    world_data: Arc<Mutex<WorldData>>,
    client_connections: Arc<Mutex<ClientConnections>>,
) -> std::io::Result<()> {
    let address = stream.peer_addr()?;
    println!("Client connected: {:?}", address);
    // transmitter and receiver
    let (tx, rx) = mpsc::channel::<String>();
    // writer stream
    let mut writer_stream = stream.try_clone()?;

    // receive msg from rx and send it to TcpStream
    thread::spawn(move || {
        while let Ok(message) = rx.recv() {
            if let Err(error) = writer_stream.write_all(message.as_bytes()) {
                eprintln!("Write error: {error}");
                break;
            }
        }
    });
    tx.send("OK hello proto=1\n".to_string())
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let reader_stream = stream.try_clone()?;
    let reader = BufReader::new(reader_stream);
    let mut username: String = "".to_string();
    let mut is_connect: bool = false;
    let mut quit: bool = false;

    // read tcpstream and handle command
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
        if !(command.command_type == CommandType::Connect) && !is_connect {
            let _ = tx.send(format!(
                "Connect before use cmd {:#?}\n",
                command.command_type
            ));
            continue;
        }
        if command.command_type == CommandType::Connect && is_connect {
            // let result = CommandResult::Err(format!("You are already connected as {:#?}", username));
            let result = CommandValue::GameError("ERR 902 ALREADY_CONNECTED\n".to_string());
            let connections = client_connections
                .lock()
                .map_err(|_| Error::other("Error mutex connections"))?;
            let _ = connections.send_cmd_result(&username.clone(), result);
            continue;
        }

        let result: Result<(CommandResult, Option<Vec<ServerEvent>>), String> = {
            let mut world = world_data
                .lock()
                .map_err(|_| std::io::Error::other("Error mutex world"))?;
            world.handle_command(&mut command)
        };
        // handle result event .rs
        let (cmd_result, event_result) = match result {
            Ok((cmd_result, event_result)) => (cmd_result, event_result),
            Err(err) => {
                println!("{}", err);
                continue;
            }
        };

        // check if connnected
        if matches!(cmd_result, CommandResult::Ok(CommandValue::ConnectValue)) {
            if [CommandType::Connect, CommandType::Quit].contains(&command.command_type) {
                if matches!(cmd_result, CommandResult::Ok(_)) {
                    let mut connection = client_connections
                        .lock()
                        .map_err(|_| Error::other("Error mutex connection".to_string()))?;
                    let _ = connection.handle_connect_quit(
                        command.clone(),
                        &mut is_connect,
                        tx.clone(),
                        &mut username,
                        &mut quit,
                    );
                }
            }
        }

        // TODO refactor handles cmd result and event result ?
        // handle cmd result
        match cmd_result {
            CommandResult::Ok(cmd_value) => {
                let message = encode_result(cmd_value);
                match message {
                    Ok(to_send) => {
                        let _ = tx.send(to_send);
                    }
                    Err(error) => {
                        println!("{}", error);
                        continue;
                    }
                }
            }
            CommandResult::Err(error) => {
                println!("{}", error);
                continue;
            }
        }
        // handle event result
        // TODO recup un Vec<ServerEvent> au lien d'un seul ServerEvent et
        // boucler dessus pour recupere un Vec<HashMap<String, String>> pour send tous les event result
        // car certaine action genere plusieur event ex: Move => EventMooveRoom + EventUpdateRoom
        if let Some(events) = event_result {
            let world = world_data
                .lock()
                .map_err(|_| std::io::Error::other("Error mutex world"))?;
            for event in events {
                let message = world.encode_event(event);
                match message {
                    Ok(dict_messages) => {
                        let connections = client_connections
                            .lock()
                            .map_err(|_| Error::other("Error mutex connections"))?;
                        for (player, message) in dict_messages.iter() {
                            let _ = connections.send_event_result(player, message.to_string());
                        }
                    }
                    Err(error) => {
                        println!("Err during encode event: {}\n", error);
                        continue;
                    }
                }
            }
        }
        // end handle result event .rs

        if quit {
            break;
        }
    }
    println!("Client disconnected");

    Ok(())
}

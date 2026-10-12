// use std::fs::read;
use std::io::{Write, BufReader, BufRead};
use std::os::linux::raw::stat;
use std::result::Result;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::sync::mpsc;

// use serde::de::value::Error;

use crate::game::config_loader::load_world_config;
use crate::game::player::Entity;
use crate::game::world_config::WorldConfig;
use crate::game::world_data::{WorldData};
use crate::network::client_connections::{ClientConnections};
use crate::protocol::commands::CommandType;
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
    let mut username: Option<String> = None;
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
        
        if command.command_type == CommandType::Connect {
            // if command.parameters.len() != 1 {
            //     tx.send("Missing name\n".to_string());
            //     continue;
            // }
            // else {
            //     username = Some(command.parameters[0].clone());
            //     let player_name = command.parameters[0].clone();
            // }
            let mut connections = client_connections.lock()
            .map_err(|_| std::io::Error::other("Error mutex connection"))?;
            if !is_connect {
                if command.parameters.len() != 1 {
                    let _ = tx.send("Missing name\n".to_string());
                }
                else {
                    is_connect = true;
                    username = Some(command.parameters[0].clone());
                    connections.add(command.parameters[0].clone(), tx.clone());
                }
                // is_connect = true;
                // username = Some(command.parameters.first().clone().cloned().ok_or("Missing name")?);
                // let player_name = username.ok_or("Missing name")?;
                // connections.add(player_name, tx.clone());

                // if let Some(username_connec) = username.clone() {
                //     connections.add(username_connec.clone(), tx.clone());
                //     let coord: (f32, f32) = (1.0, 4.0);
                //     let spawn: String = state.world_config.world.locations.get("start").unwrap().name.clone();
                //     let player_entity: Entity = Entity::nouvelle(username_connec, coord,true, 20, spawn);
                //     state.add_player(player_entity);
                // }
            }
            else {
                if let Some(username_connec) = username.clone() {
                    tx.send(format!("Err already connected as {}", username_connec)).map_err(|error| std::io::Error::other(error.to_string()))?;
                }
                continue;
            }
        }
        else {
            if !is_connect {
                tx.send("Err not connected\n".to_string()).map_err(|error| std::io::Error::other(error.to_string()))?;
                continue;
            }
        }


        // if username.is_none() && !is_connect {
        //     tx.send("ERR not connected\n".to_string()).map_err(|error| {
        //         std::io::Error::other(error.to_string())
        //     })?;
        //     continue;
        // }

        command.username = username.clone();

        let result = {
            let mut world = world_data.lock().map_err(|_| {
                std::io::Error::other("Error mutex world")
            })?;
            world.handle_command(command)
        };
        // let message: String = serde_json::to_string(&result)?;
        if let Some(username_connect) = username.clone() {
            let connection = client_connections.lock().map_err(|_| std::io::Error::other("Error mutex connection"))?;
            let _ = connection.send_message(&username_connect, result);
        }
    }

    if let Some(ref name) = username {
        let mut connections = client_connections.lock().map_err(|_| {
            std::io::Error::other("Error mutex connections")
        })?;
        connections.remove(name.clone());
        let mut world = world_data.lock().map_err(|_| {
            std::io::Error::other("Error mutex world")
        })?;
        world.remove_player(name.clone());
    }
    println!("Client disconnected");

    Ok(())
}

// use std::fs::read;
use std::io::{Write, BufReader, BufRead};
use std::result::Result;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::sync::mpsc;

// use serde::de::value::Error;

use crate::game::config_loader::load_world_config;
use crate::game::world_config::WorldConfig;
use crate::game::world_data::{WorldData, CommandResult};
use crate::network::client_connections::{ClientConnections};
use crate::protocol::commands::CommandType;
use crate::protocol::decoder::{decode};
// enum ConnectionState {
//     Connected,
//     Authenticated { username: String },
// }

// struct ClientConnection {
//     stream: TcpStream,
//     state: ConnectionState,
// }

// impl ClientConnection {
//     pub fn new(stream: TcpStream, state: ConnectionState) -> ClientConnection {
//         ClientConnection {
//             stream: (stream),
//             state: (state),
//         }
//     }
// }

pub fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data:Arc<Mutex<WorldData>> = Arc::new(Mutex::new(WorldData::new(world_config)));
    // let client_connections = ClientConnections::new();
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
                // let world: Arc<Mutex<WorldData>> = Arc::clone(&world_data);
                // thread::spawn(move || {
                //     let mut stream = stream;
                //     let result = {
                //         let mut world = match world.lock() {
                //             Ok(world) => world,
                //             Err(error) => {
                //                 eprintln!("World lock error: {error}");
                //                 return;
                //             }
                //         };
                //     };
                // });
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


    for line in reader.lines() {
        let line = line?;

        let command = match decode(&line) {
            Ok(command) => command,
            Err(error) => {
                eprintln!("Invalid command from {address}: {error:?}");
                continue;
            }
        };

        let is_connect = matches!(
            &command.command_type,
            CommandType::Connect
        );

        if username.is_none() && !is_connect {
            tx.send("ERR not connected\n".to_string()).map_err(|error| {
                std::io::Error::other(error.to_string())
            })?;
            continue;
        }

        let requested_name = if is_connect {
            command.parameters.first().cloned()
        } else {
            None
        };

        let result = {
            let mut world = world_data.lock().map_err(|_| {
                std::io::Error::other("Error mutex world")
            })?;
            world.handle_command(command)
        };

        match result {
            CommandResult::Ok(message) => {
                if is_connect {
                    if let Some(name) = requested_name {
                        let mut connections = client_connections.lock().map_err(|_| {
                            std::io::Error::other(
                                "Error mutex connection"
                            )
                        })?;

                        connections.add(name.clone(), tx.clone());
                        username = Some(name);
                    }
                }

                tx.send(message).map_err(|error| {
                    std::io::Error::other(error.to_string())
                })?;
            }
            CommandResult::Err(message) => {
                tx.send(message).map_err(|error| {
                    std::io::Error::other(error.to_string())
                })?;
            }
        }
    }

    if let Some(name) = username {
        let mut connections = client_connections.lock().map_err(|_| {
            std::io::Error::other("Error mutex connections")
        })?;
        connections.remove(name);
    }

        // let result = decode(&line);
        // println!("Received: {}", line);
        // match result {
        //     Ok(command) => {
        //         println!("Command is {:?}", command.command_type);
        //         world_data.lock();
        //         let cmd_result = world_data.handle_command(command);
        //         match cmd_result {
        //             CommandResult::Ok(message) => {
        //                 stream.write_all(message.as_bytes())?;
        //             }
        //             CommandResult::Err(message) => {
        //                 stream.write_all(message.as_bytes())?;
        //             }
        //         }
        //     }
        //     Err(error) => {
        //         eprintln!("{:?}", error);
        //     }
        // }
    // }
    println!("Client disconnected");

    Ok(())
}

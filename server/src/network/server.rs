// use std::fs::read;
use std::io::{BufRead, BufReader, Error, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::result::Result;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

// use serde::de::value::Error;
use super::game_loop_thread::game_loop_thread;
use crate::game::config_loader::load_world_config;
use crate::game::struct_world_config::WorldConfig;
use crate::game::struct_world_data::WorldData;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::decoder::decode;
use crate::protocol::struct_commands::{Command, CommandType};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

pub fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data: Arc<Mutex<WorldData>> =
        Arc::new(Mutex::new(WorldData::new(world_config)));
    let (srv_box_tx, srv_box_rx) = mpsc::channel::<Command>();

    thread::spawn(move || game_loop_thread(world_data, client_connections, srv_box_rx));

    println!("Server started");

    // TODO mettre l'adress dans un .env pour la modifier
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
                    if let Err(error) =
                        handle_connection(stream, world, connections)
                    {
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

fn send_error(tx: &mpsc::Sender<String>, error: &ProtocolError) {
    println!("{}: {:?}", error.to_response(), error);
    let _ = tx.send(format!("{}\n", error.to_response()));
}

pub fn handle_connection(
    stream: TcpStream,
    world_data: Arc<Mutex<WorldData>>,
    client_connections: Arc<Mutex<ClientConnections>>,
    server_box_tx: mpsc::Receiver<Command>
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
    let message = CommandValue::HelloValue.to_response();
    match message {
        Ok(to_send) => {
            let _ = tx.send(format!("{}\n", to_send));
        }
        Err(_) => send_error(&tx, &ProtocolError::SendFailed),
    }
    let reader_stream = stream.try_clone().inspect_err(|_| {
        send_error(&tx, &ProtocolError::ConnectionFailed);
    })?;
    let reader = BufReader::new(reader_stream);
    let mut username: String = "".to_string();
    let mut is_connect: bool = false;
    let mut quit: bool = false;

    // read tcpstream and handle command
    // TODO split au lieu de lines : lines() coupe la connexion sur de l'UTF-8 invalide

    for line in reader.lines() {
        if line
            .as_ref()
            .is_err_and(|e| e.kind() == ErrorKind::InvalidData)
        {
            eprintln!(
                "Invalid command from {address}: {:?}",
                ProtocolError::InvalidUtf8
            );
            send_error(&tx, &ProtocolError::InvalidUtf8);
            continue;
        }
        let line = match line {
            Ok(line) => line,
            Err(_) => {
                break;
            }
        };

        let mut command = match decode(&line) {
            Ok(command) => command,
            Err(error) => {
                eprintln!("Invalid command from {address}: {error:?}");
                send_error(&tx, &error);
                continue;
            }
        };
        if username != "" {
            command.username = username.clone();
        }
        if !(command.command_type == CommandType::Connect) && !is_connect {
            send_error(&tx, &ProtocolError::NotConnected);
            continue;
        }
        if command.command_type == CommandType::Connect && is_connect {
            send_error(&tx, &ProtocolError::AlreadyConnected);
            continue;
        }

        if server_inbox_tx.send(command).is_err() {
            break;
        }
        // let result: Result<
        //     (CommandValue, Option<Vec<ServerEvent>>),
        //     ProtocolError,
        // > = {
        //     let mut world = world_data
        //         .lock()
        //         .map_err(|_| std::io::Error::other("Error mutex world"))?;
        //     world.handle_command(&mut command)
        // };
        // // handle result event .rs
        // let (cmd_result, event_result) = match result {
        //     Ok((cmd_result, event_result)) => (cmd_result, event_result),
        //     Err(err) => {
        //         send_error(&tx, &err);
        //         continue;
        //     }
        // };

        // // check if connnected
        // if [CommandType::Connect, CommandType::Quit]
        //     .contains(&command.command_type)
        // {
        //     let mut connection = client_connections.lock().map_err(|_| {
        //         Error::other("Error mutex connection".to_string())
        //     })?;
        //     let _ = connection.handle_connect_quit(
        //         command.clone(),
        //         &mut is_connect,
        //         tx.clone(),
        //         &mut username,
        //         &mut quit,
        //     );
        // }

        // // TODO refactor handles cmd result and event result ?
        // // handle cmd result

        // let message = cmd_result.to_response();
        // match message {
        //     Ok(to_send) => {
        //         let _ = tx.send(format!("{}\n", to_send));
        //     }
        //     Err(error) => {
        //         println!("{}", error);
        //         send_error(&tx, &ProtocolError::SendFailed);
        //         continue;
        //     }
        // }

        // // handle event result
        // if let Some(events) = event_result {
        //     let world = world_data
        //         .lock()
        //         .map_err(|_| std::io::Error::other("Error mutex world"))?;
        //     for event in events {
        //         let message = world.encode_event(event);
        //         match message {
        //             Ok((line, recipients)) => {
        //                 let connections =
        //                     client_connections.lock().map_err(|_| {
        //                         Error::other("Error mutex connections")
        //                     })?;
        //                 for player in recipients.iter() {
        //                     let _ = connections
        //                         .send_event_result(player, line.clone());
        //                 }
        //             }
        //             Err(error) => {
        //                 println!("Err during encode event: {:?}\n", error);
        //                 continue;
        //             }
        //         }
        //     }
        // }
        // // end handle result event .rs

        // if quit {
        //     break;
        // }

    }
    if is_connect {
        let mut quit_command = Command {
            command_type: CommandType::Quit,
            parameters: vec![],
            username: username.clone(),
        };
        let mut world = world_data
            .lock()
            .map_err(|_| std::io::Error::other("Error mutex world"))?;
        let _ = world.cmd_quit(&mut quit_command);
        let mut connection = client_connections
            .lock()
            .map_err(|_| Error::other("Error mutex connection".to_string()))?;
        connection.remove(username.clone());
    }
    println!("Client disconnected");

    Ok(())
}

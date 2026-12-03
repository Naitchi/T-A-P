use std::io::{BufRead, BufReader};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::result::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::client_rx::client_rx;
use super::game_loop_thread::game_loop_thread;
use crate::game::config_loader::load_world_config;
use crate::game::struct_world_config::WorldConfig;
use crate::game::struct_world_data::WorldData;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::decoder::decode;
use crate::protocol::struct_commands::{Command, CommandType};
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError};
use uuid::Uuid;

// pub fn run_server() -> Result<(), Box<dyn std::error::Error>> {
pub fn run_server() -> Result<(), ProtocolError> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data: Arc<Mutex<WorldData>> =
        Arc::new(Mutex::new(WorldData::new(world_config)?));
    let (srv_box_tx, srv_box_rx) = mpsc::channel::<Command>();

    log(Level::Info, "Server started", json!({}));

    // TODO mettre l'adress dans un .env pour la modifier
    let listener = TcpListener::bind("0.0.0.0:4242").map_err(|e| {
        ProtocolError::internal(format!("Error TCP listener: {}", e).as_ref())
    })?;
    let client_connections = Arc::new(Mutex::new(ClientConnections::new()));
    let thread_connections = client_connections.clone();
    thread::spawn(move || {
        game_loop_thread(&world_data, &thread_connections.clone(), srv_box_rx)
    });
    for result in listener.incoming() {
        match result {
            Ok(stream) => {
                let connections = client_connections.clone();

                let clone_tx_box = srv_box_tx.clone();
                thread::spawn(move || {
                    if let Err(error) = handle_connection(
                        stream,
                        connections.clone(),
                        clone_tx_box,
                    ) {
                        eprintln!("Client handler error: {:#?}", error);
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

pub fn send_error(tx: &mpsc::Sender<String>, error: &ProtocolError) {
    println!("{}: {:?}", error.to_response(), error);
    let _ = tx.send(format!("{}\n", error.to_response()));
}

pub fn handle_connection(
    stream: TcpStream,
    client_connections: Arc<Mutex<ClientConnections>>,
    server_box_tx: mpsc::Sender<Command>,
) -> Result<(), ProtocolError> {
    let address = stream
        .peer_addr()
        .map_err(|e| ProtocolError::internal("Error stream.peer_addr"))?;
    println!("Client connected: {:?}", address);

    // transmitter and receiver
    let (tx, rx) = mpsc::channel::<String>();
    let mut tmp_id = Uuid::new_v4().to_string();

    println!("Debug server response");
    let mut conn = client_connections
        .lock()
        .map_err(|e| ProtocolError::internal(&e.to_string()))
        .unwrap();
    println!("Debug server response");

    conn.add(tmp_id.to_string(), tx.clone());
    drop(conn);
    let writer_stream: TcpStream = stream
        .try_clone()
        .map_err(|e| ProtocolError::internal("Error try clone stream"))?;

    // receive msg from rx and send it to TcpStream
    let quit = Arc::new(AtomicBool::new(false));
    let thread_quit = Arc::clone(&quit);
    let is_connect = Arc::new(AtomicBool::new(false));
    let thread_is_connect = Arc::clone(&is_connect);
    // let mut username: String = "".to_string();
    let username = Arc::new(Mutex::new(String::from(tmp_id.clone())));
    let thread_username = Arc::clone(&username);
    thread::spawn(move || {
        client_rx(
            thread_is_connect,
            thread_quit,
            thread_username,
            rx,
            writer_stream,
        )
    });
    let message = CommandValue::HelloValue.to_response();
    match message {
        Ok(to_send) => {
            let _ = tx.send(format!("{}\n", to_send));
        }
        Err(_) => send_error(&tx, &ProtocolError::SendFailed),
    }
    let reader_stream = stream
        .try_clone()
        .inspect_err(|_| {
            send_error(&tx, &ProtocolError::ConnectionFailed);
        })
        .map_err(|e| ProtocolError::internal("Error try clone stream"))?;
    reader_stream
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(|e| ProtocolError::internal("Error set read timeout"))?;

    let mut reader = BufReader::new(reader_stream);

    // read tcpstream and handle command
    // TODO split au lieu de lines : lines() coupe la connexion sur de l'UTF-8 invalide

    let mut line = String::new();
    while !quit.load(Ordering::SeqCst) {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                let mut conn = client_connections.lock().unwrap();
                let usr_name = username.lock().unwrap().clone();
                conn.remove(usr_name.clone());
                drop(conn);
                drop(usr_name);
                break;
            }
            Ok(_) => {
                let command = match decode(&line) {
                    Ok(mut command) => {
                        let mutex_username = username.lock().unwrap().clone();
                        if mutex_username == tmp_id {
                            command.username = tmp_id.clone();
                        } else {
                            let mut conn = client_connections.lock().unwrap();
                            conn.add(mutex_username.clone(), tx.clone());
                            conn.remove(tmp_id.clone());
                            tmp_id = mutex_username.clone();
                            command.username = tmp_id.clone();
                        }
                        command
                    }
                    Err(error) => {
                        eprintln!("Invalid command from {address}: {error:?}");
                        send_error(&tx, &error);
                        continue;
                    }
                };
                if !(command.command_type == CommandType::Connect)
                    && !is_connect.load(Ordering::SeqCst)
                {
                    send_error(&tx, &ProtocolError::NotConnected);
                    continue;
                }
                if command.command_type == CommandType::Connect
                    && is_connect.load(Ordering::SeqCst)
                {
                    send_error(&tx, &ProtocolError::AlreadyConnected);
                    continue;
                }

                if server_box_tx.send(command).is_err() {
                    break;
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
                eprintln!(
                    "Invalid command from {address}: {:?}",
                    ProtocolError::InvalidUtf8
                );
                send_error(&tx, &ProtocolError::InvalidUtf8);
                continue;
            }

            Err(error) => {
                eprintln!("Read error: {error}");
                break;
            }
        }
    }
    if !quit.load(Ordering::SeqCst) {
        let usr_name = username.lock().unwrap().clone();
        let command_quit = Command {
            command_type: CommandType::Quit,
            parameters: vec![],
            username: usr_name,
        };
        let _ = server_box_tx.send(command_quit);
    }

    println!("Client disconnected");
    stream.shutdown(Shutdown::Both).map_err(|e| {
        ProtocolError::internal("Error durung stream.shutdown")
    })?;

    Ok(())
}

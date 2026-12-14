use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::result::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::abuse::{
    track_connection, RateWindow, CONN_MAX_PER_IP, CONN_WINDOW,
    FLOOD_MAX_COMMANDS, FLOOD_WINDOW,
};
use super::client_rx::client_rx;
use super::game_loop_thread::game_loop_thread;
use crate::game::config_loader::load_world_config;
use crate::game::struct_world_config::WorldConfig;
use crate::game::struct_world_data::WorldData;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::decoder::decode;
use crate::protocol::struct_commands::{Command, CommandType};
use crate::utils::lock::lock_or_recover;
use crate::utils::logger::{log, short, Level};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError};
use uuid::Uuid;

const MAX_OCTETS_BY_LINE: u16 = 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
pub fn get_port() -> String {
    let address =
        std::env::var("SERVER_ADDR").unwrap_or("127.0.0.1:4242".to_string());
    let splited_string = address.rsplit_once(":");
    if let Some((_, port)) = splited_string {
        if let Ok(port_nbr) = port.parse::<u16>() {
            if port_nbr > 0 {
                return port.to_string();
            }
        }
    }
    log(
        Level::Warn,
        "address_env_invalid",
        json!({"value":address, "fallback":"4242"}),
    );
    "4242".to_string()
}

pub fn run_server() -> Result<(), ProtocolError> {
    let world_config: WorldConfig = load_world_config()?;
    let world_data: Arc<Mutex<WorldData>> =
        Arc::new(Mutex::new(WorldData::new(world_config)?));
    let (srv_box_tx, srv_box_rx) = mpsc::channel::<Command>();

    let server_address = format!("0.0.0.0:{}", get_port());
    let listener = TcpListener::bind(&server_address).map_err(|e| {
        ProtocolError::internal(format!("Error TCP listener: {}", e).as_ref())
    })?;
    log(
        Level::Info,
        "server_started",
        json!({ "address": server_address }),
    );
    let client_connections = Arc::new(Mutex::new(ClientConnections::new()));
    let thread_connections = client_connections.clone();
    thread::spawn(move || {
        game_loop_thread(&world_data, &thread_connections.clone(), srv_box_rx)
    });
    let mut conn_history: HashMap<IpAddr, Vec<Instant>> = HashMap::new();
    for result in listener.incoming() {
        match result {
            Ok(stream) => {
                if let Ok(peer) = stream.peer_addr() {
                    let count = track_connection(&mut conn_history, peer.ip());
                    if count > CONN_MAX_PER_IP {
                        if count == CONN_MAX_PER_IP + 1 {
                            log(
                                Level::Warn,
                                "rapid_connections",
                                json!({
                                    "ip": peer.ip().to_string(),
                                    "limit": CONN_MAX_PER_IP,
                                    "window_s": CONN_WINDOW.as_secs(),
                                }),
                            );
                        }
                        let _ = stream.shutdown(Shutdown::Both);
                        continue;
                    }
                }
                let connections = client_connections.clone();

                let clone_tx_box = srv_box_tx.clone();
                thread::spawn(move || {
                    if let Err(error) = handle_connection(
                        stream,
                        connections.clone(),
                        clone_tx_box,
                    ) {
                        log(
                            Level::Error,
                            "client_handler_error",
                            json!({ "error": format!("{:?}", error) }),
                        );
                    }
                });
            }
            Err(error) => {
                log(
                    Level::Error,
                    "accept_error",
                    json!({ "error": error.to_string() }),
                );
            }
        }
    }
    Ok(())
}

pub fn send_error(
    tx: &mpsc::Sender<String>,
    error: &ProtocolError,
    player: &str,
) {
    let level = match error {
        ProtocolError::InternalError(_)
        | ProtocolError::ConnectionFailed
        | ProtocolError::SendFailed => Level::Error,
        _ => Level::Warn,
    };
    let mut fields = json!({ "player": player, "line": error.to_response() });
    if let ProtocolError::InternalError(detail) = error {
        fields["detail"] = json!(detail.trim());
    }
    log(level, "error_sent", fields);
    let _ = tx.send(format!("{}\n", error.to_response()));
}

pub fn handle_connection(
    stream: TcpStream,
    client_connections: Arc<Mutex<ClientConnections>>,
    server_box_tx: mpsc::Sender<Command>,
) -> Result<(), ProtocolError> {
    let address = stream
        .peer_addr()
        .map_err(|e| {
            ProtocolError::internal(&format!("Error stream.peer_addr: {}", e))
        })?
        .to_string();
    let connected_at = Instant::now();
    log(Level::Info, "client_connected", json!({ "addr": address }));

    // transmitter and receiver
    let (tx, rx) = mpsc::channel::<String>();
    let mut tmp_id = Uuid::new_v4().to_string();

    let mut conn = lock_or_recover(&client_connections);

    conn.add(tmp_id.to_string(), tx.clone());
    drop(conn);
    let writer_stream: TcpStream = stream.try_clone().map_err(|e| {
        ProtocolError::internal(&format!("Error try clone stream: {}", e))
    })?;

    // receive msg from rx and send it to TcpStream
    let quit = Arc::new(AtomicBool::new(false));
    let thread_quit = Arc::clone(&quit);
    let is_connect = Arc::new(AtomicBool::new(false));
    let thread_is_connect = Arc::clone(&is_connect);
    let username = Arc::new(Mutex::new(tmp_id.clone()));
    let thread_username = Arc::clone(&username);
    let (connect_done_tx, connect_done_rx) = mpsc::channel::<()>();
    thread::spawn(move || {
        client_rx(
            thread_is_connect,
            thread_quit,
            thread_username,
            rx,
            writer_stream,
            connect_done_tx,
        )
    });
    let message = CommandValue::HelloValue.to_response();
    match message {
        Ok(to_send) => {
            let _ = tx.send(format!("{}\n", to_send));
        }
        Err(_) => send_error(&tx, &ProtocolError::SendFailed, &tmp_id),
    }
    let reader_stream = stream
        .try_clone()
        .inspect_err(|_| {
            send_error(&tx, &ProtocolError::ConnectionFailed, &tmp_id);
        })
        .map_err(|e| {
            ProtocolError::internal(&format!("Error try clone stream: {}", e))
        })?;
    reader_stream
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(|e| {
            ProtocolError::internal(&format!("Error set read timeout: {}", e))
        })?;

    let mut reader = BufReader::new(reader_stream);

    // read tcpstream and handle command

    let max_line = usize::from(MAX_OCTETS_BY_LINE);
    let mut reason = "quit";
    let mut quit_sent = false;
    let mut buf: Vec<u8> = Vec::new();
    let mut skipping = false;
    let mut flood = RateWindow::new();
    while !quit.load(Ordering::SeqCst) {
        let room = (max_line + 1 - buf.len()) as u64;
        match (&mut reader).take(room).read_until(b'\n', &mut buf) {
            Ok(0) => {
                let mut conn = lock_or_recover(&client_connections);
                let usr_name = lock_or_recover(&username).clone();
                conn.remove(usr_name.clone());
                drop(conn);
                drop(usr_name);
                reason = "connection_closed";
                break;
            }
            Ok(_) => {
                if buf.last() != Some(&b'\n') {
                    if buf.len() > max_line {
                        if !skipping {
                            skipping = true;
                            let player = lock_or_recover(&username).clone();
                            log(
                                Level::Warn,
                                "line_too_long",
                                json!({
                                    "addr": address,
                                    "player": player,
                                    "limit": MAX_OCTETS_BY_LINE,
                                    "preview": short(&String::from_utf8_lossy(&buf)),
                                }),
                            );
                            send_error(
                                &tx,
                                &ProtocolError::LineTooLong,
                                &player,
                            );
                        }
                        buf.clear();
                    }
                    continue;
                }
                if skipping {
                    skipping = false;
                    buf.clear();
                    continue;
                }
                let line = match String::from_utf8(std::mem::take(&mut buf)) {
                    Ok(line) => line,
                    Err(_) => {
                        let player = lock_or_recover(&username).clone();
                        log(
                            Level::Warn,
                            "invalid_command",
                            json!({ "addr": address, "player": player, "reason": "invalid UTF-8" }),
                        );
                        send_error(&tx, &ProtocolError::InvalidUtf8, &player);
                        continue;
                    }
                };
                let count = flood.hit();
                if count > FLOOD_MAX_COMMANDS {
                    if count == FLOOD_MAX_COMMANDS + 1 {
                        log(
                            Level::Warn,
                            "command_flood",
                            json!({
                                "addr": address,
                                "player": username.lock().unwrap().clone(),
                                "limit": FLOOD_MAX_COMMANDS,
                                "window_ms": FLOOD_WINDOW.as_millis() as u64,
                            }),
                        );
                    }
                    continue;
                }
                let keyword = line
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_uppercase();
                let command = match decode(&line) {
                    Ok(mut command) => {
                        let mutex_username =
                            lock_or_recover(&username).clone();
                        if mutex_username == tmp_id {
                            command.username = tmp_id.clone();
                        } else {
                            let mut conn =
                                lock_or_recover(&client_connections);
                            conn.add(mutex_username.clone(), tx.clone());
                            conn.remove(tmp_id.clone());
                            tmp_id = mutex_username.clone();
                            command.username = tmp_id.clone();
                        }
                        command
                    }
                    Err(error) => {
                        let player = lock_or_recover(&username).clone();
                        log(
                            Level::Warn,
                            "invalid_command",
                            json!({ "addr": address, "player": player, "line": short(&line) }),
                        );
                        send_error(&tx, &error, &player);
                        continue;
                    }
                };
                log(
                    Level::Info,
                    "command_received",
                    json!({
                        "addr": address,
                        "player": command.username,
                        "command": keyword,
                        "params": command.parameters,
                    }),
                );
                if !(command.command_type == CommandType::Connect)
                    && !is_connect.load(Ordering::SeqCst)
                {
                    send_error(
                        &tx,
                        &ProtocolError::NotConnected,
                        &command.username,
                    );
                    continue;
                }
                if command.command_type == CommandType::Connect
                    && is_connect.load(Ordering::SeqCst)
                {
                    send_error(
                        &tx,
                        &ProtocolError::AlreadyConnected,
                        &command.username,
                    );
                    continue;
                }

                if command.command_type == CommandType::Quit {
                    quit_sent = true;
                }
                let waits_for_connect =
                    command.command_type == CommandType::Connect;
                if server_box_tx.send(command).is_err() {
                    reason = "game_loop_stopped";
                    break;
                }
                if waits_for_connect {
                    match connect_done_rx.recv_timeout(CONNECT_TIMEOUT) {
                        Ok(()) => {}
                        Err(RecvTimeoutError::Timeout) => log(
                            Level::Warn,
                            "connect_timeout",
                            json!({ "addr": address }),
                        ),
                        Err(RecvTimeoutError::Disconnected) => {
                            reason = "writer_stopped";
                            break;
                        }
                    }
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(error) => {
                let player = lock_or_recover(&username).clone();
                log(
                    Level::Warn,
                    "read_error",
                    json!({ "addr": address, "player": player, "error": error.to_string() }),
                );
                reason = "read_error";
                break;
            }
        }
    }
    let usr_name = lock_or_recover(&username).clone();
    if is_connect.load(Ordering::SeqCst) && !quit_sent {
        let command_quit = Command {
            command_type: CommandType::Quit,
            parameters: vec![],
            username: usr_name.clone(),
        };
        let _ = server_box_tx.send(command_quit);
    }
    if quit_sent {
        reason = "quit";
    }

    log(
        Level::Info,
        "client_disconnected",
        json!({
            "addr": address,
            "player": usr_name,
            "reason": reason,
            "session_ms": connected_at.elapsed().as_millis() as u64,
        }),
    );
    let _ = stream.shutdown(Shutdown::Both);

    Ok(())
}

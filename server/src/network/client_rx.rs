use std::io::Write;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use crate::utils::logger::{log, Level};
use serde_json::json;

pub fn client_rx(
    is_connect: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    username: Arc<Mutex<String>>,
    rx: Receiver<String>,
    mut writer_stream: TcpStream,
) {
    while let Ok(message) = rx.recv() {
        match message.as_str() {
            "CLIENT QUIT" => {
                quit.store(true, Ordering::SeqCst);
                break;
            }
            s if s.starts_with("CLIENT CONNECT ") => {
                let name = s.strip_prefix("CLIENT CONNECT ").unwrap();
                let mut mtx_username = username.lock().unwrap();
                *mtx_username = name.to_string();
                is_connect.store(true, Ordering::SeqCst);
            }
            _ => {
                if let Err(error) = writer_stream.write_all(message.as_bytes()) {
                    let player = username.lock().unwrap().clone();
                    log(
                        Level::Warn,
                        "write_error",
                        json!({ "player": player, "error": error.to_string() }),
                    );
                    break;
                }
            }
        }
    }
}

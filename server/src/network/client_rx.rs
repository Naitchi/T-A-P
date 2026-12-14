use std::io::Write;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use crate::utils::lock::lock_or_recover;
use crate::utils::logger::{log, Level};
use serde_json::json;

pub fn client_rx(
    is_connect: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    username: Arc<Mutex<String>>,
    rx: Receiver<String>,
    mut writer_stream: TcpStream,
    connect_done: Sender<()>,
) {
    while let Ok(message) = rx.recv() {
        if message == "CLIENT QUIT" {
            quit.store(true, Ordering::SeqCst);
            break;
        } else if message == "CLIENT CONNECT_FAILED" {
            let _ = connect_done.send(());
        } else if let Some(name) = message.strip_prefix("CLIENT CONNECT ") {
            let mut mtx_username = lock_or_recover(&username);
            *mtx_username = name.to_string();
            is_connect.store(true, Ordering::SeqCst);
            drop(mtx_username);
            let _ = connect_done.send(());
        } else if let Err(error) = writer_stream.write_all(message.as_bytes())
        {
            let player = lock_or_recover(&username).clone();
            log(
                Level::Warn,
                "write_error",
                json!({ "player": player, "error": error.to_string() }),
            );
            break;
        }
    }
}

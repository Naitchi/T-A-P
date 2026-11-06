use std::sync::mpsc::Receiver;
use std::sync::{Mutex, Arc};
use std::sync::atomic::{AtomicBool, Ordering};
use std::net::TcpStream;
use std::io::Write;



pub fn client_rx(
    is_connect: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    username: Arc<Mutex<String>>,
    rx: Receiver<String>,
    mut writer_stream: TcpStream) {
        while let Ok(message) = rx.recv() {
            println!("Debug client rx => {}\n", message);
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
                        eprintln!("Write error: {error}");
                        break;
                    }
                }
            }
        }
    }
use shared::protocol::CommandValue;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::mpsc::{
    self, Receiver,
    TryRecvError::{Disconnected, Empty},
};
use std::thread;

pub trait ServerListener {
    fn event_box(&self) -> &Option<Receiver<String>>;
    fn handle_server_line(&mut self, line: String);

    fn handle_all_server_lines(&mut self) -> Result<(), String> {
        loop {
            if let Some(event_box) = self.event_box() {
                match event_box.try_recv() {
                    Ok(line) => self.handle_server_line(line),
                    Err(Empty) => {
                        break;
                    }
                    Err(Disconnected) => {
                        return Err(
                            "Error while fetching events: Server Disconnected"
                                .to_string(),
                        );
                    }
                }
            } else {
                break;
            }
        }
        Ok(())
    }
}

pub fn server_address() -> String {
    std::env::var("SERVER_ADDR").unwrap_or("127.0.0.1:4242".to_string())
}

pub fn init() -> Result<(TcpStream, Receiver<String>), String> {
    let address = server_address();
    let stream = TcpStream::connect(&address).map_err(|e| {
        format!("Error while connecting to the server {address} (SERVER_ADDR in .env): {e}")
    })?;
    let writer = stream
        .try_clone()
        .map_err(|e| format!("Error while cloning the stream: {e}"))?;
    let mut reader = BufReader::new(stream);

    let mut connection_res = String::new();
    reader.read_line(&mut connection_res).map_err(|e| {
        format!("Error while reading the server greeting: {e}")
    })?;
    connection_res = connection_res.trim_end().to_string();

    let hello_value = CommandValue::HelloValue
        .to_response()
        .map_err(|e| e.to_string())?;
    if !connection_res.starts_with(&hello_value) {
        return Err(format!(
            "Error with the server response: {connection_res}"
        ));
    }

    let (sender, event_box) = mpsc::channel();
    thread::spawn(move || {
        for line in reader.lines() {
            match line {
                Ok(line) => {
                    if sender.send(line).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    Ok((writer, event_box))
}

pub fn send_command_to_serv(
    writer: &mut Option<TcpStream>,
    command: &str,
) -> Result<(), String> {
    if let Some(writer) = writer {
        writer
            .write_all(format!("{command}\n").as_bytes())
            .map_err(|e| {
                format!("Error while sending a command to the server: {e}")
            })?;
        return Ok(());
    }
    return Err("No writer to send a command on.".to_string());
}

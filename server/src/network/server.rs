use std::io::{Result, Write, BufReader, BufRead};
use std::net::{TcpListener, TcpStream};

use crate::game::world_data::{WorldData, CommandResult};
use crate::protocol::commands::{parse_command};
enum ConnectionState {
    Connected,
    Authenticated { username: String },
}

struct ClientConnection {
    stream: TcpStream,
    state: ConnectionState,
}

impl ClientConnection {
    pub fn new(stream: TcpStream, state: ConnectionState) -> ClientConnection {
        ClientConnection {
            stream: (stream),
            state: (state),
        }
    }
}

pub fn run_server() -> Result<()> {
    let world_data: &mut WorldData = &mut WorldData::new();
    println!("Server started");

    // plus tard mettre l'adress dans un .env pour la modifier
    let listener = TcpListener::bind("0.0.0.0:4242")?;
    // let file = File::create("logs.json");
    // let logs = Vect::new();
    let mut client_connections: Vec<ClientConnection>;
    client_connections = Vec::new();
    for result in listener.incoming() {
        match result {
            Ok(mut stream) => {
                if let Err(error) = handle_connection(&mut stream, world_data) {
                    eprintln!("Client handling error: {}", error)
                } else {
                    client_connections
                        .push(ClientConnection::new(stream, ConnectionState::Connected))
                }
            }
            Err(error) => {
                eprintln!("Connection error: {}", error);
            }
        }
    }
    Ok(())
}

pub fn handle_connection(stream: &mut TcpStream, server: &mut WorldData) -> Result<()> {
    println!("Client connected: {:?}", stream.peer_addr());
    stream.write_all(b"OK hello proto=1\n");

    let reader_stream = stream.try_clone()?;
    let reader = BufReader::new(reader_stream);

    for line in reader.lines() {
        let line = line?;
        let result = parse_command(&line);
        println!("Received: {}", line);
        match result {
            Ok(command) => {
                println!("Command is {:?}", command.command_type);
                let cmd_result = server.handle_command(command);
                match cmd_result {
                    CommandResult::Ok(message) => {
                        stream.write_all(message.as_bytes())?;
                    }
                    CommandResult::Err(message) => {
                        stream.write_all(message.as_bytes())?;
                    }
                }
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }
    println!("Client disconnected");

    Ok(())
}

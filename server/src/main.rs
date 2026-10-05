mod commands;
mod server;
mod player;

use std::io::{BufRead, BufReader, Write, Result};
use std::net::{TcpListener, TcpStream};

use commands::{parse_command, CommandResult};
use server::{Server};


fn handle_client(mut stream: TcpStream, server: &mut Server) -> Result<()> {

    println!("Client connected: {:?}", stream.peer_addr());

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

fn run_server() -> Result<()> {
    let server = &mut Server::new();
    println!("Server started");

    let listener = TcpListener::bind("0.0.0.0:4242")?;

    for result in listener.incoming(){
        match result {
            Ok(stream) => {
                if let Err(error) = handle_client(stream, &mut server){
                    eprintln!("Client handling error: {}", error)
                }
            }
            Err(error) => {
                eprintln!("Connection error: {}", error);
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if let Err(error) = run_server() {
        eprintln!("Server error: {}", error);
    }
    Ok(())
}
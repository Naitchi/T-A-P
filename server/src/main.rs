mod commands;

use std::io::{BufRead, BufReader, Write, Result};
use std::net::{TcpListener, TcpStream};

use commands::{parse_command, CommandType, Command, CommandResult};

fn handle_command(command: Command, stream: &mut TcpStream){
    let result = match command.command_type {
        CommandType::CONNECT => command.connect(),
        CommandType::LOOK => command.connect(),
        CommandType::MOVE=> command.connect(),
        CommandType::CHAT=> command.connect(),
        CommandType::TAKE=> command.connect(),
        CommandType::DROP=> command.connect(),
        CommandType::INVENTORY=> command.connect(),
        CommandType::TALK => command.connect(),
        CommandType::ATTACK => command.connect(),
        CommandType::STATUS => command.connect(),
        CommandType::QUEST => command.connect(),
        CommandType::QUESTS => command.connect(),
        CommandType::WHO => command.connect(),
        CommandType::GROUP => command.connect(),
        CommandType::QUIT => command.connect(),
    };
    match result {
        CommandResult::Ok(message) => {
            stream.write_all(message.as_bytes());
        }
        CommandResult::Err(message) => {
            stream.write_all(message.as_bytes());
        }
    }
}

fn handle_client(mut stream: TcpStream) -> Result<()> {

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
                handle_command(command, &mut stream);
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

    println!("Server started");

    let listener = TcpListener::bind("0.0.0.0:4242")?;

    for result in listener.incoming(){
        match result {
            Ok(stream) => {
                if let Err(error) = handle_client(stream){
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
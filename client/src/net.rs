use std::io::{self, BufReader, Error, Read, Result, Write};
use std::net::TcpStream;
use std::thread::{self, JoinHandle};

pub fn connect_to_serv(
    &mut reader: JoinHandle<()>,
    &mut raw_logs: Vec<String>,
) -> Result<TcpStream, Error> {
    let stream = TcpStream::connect("0.0.0.0:4242")?;

    let read_half = stream.try_clone()?;
    let mut write_half = stream;

    reader = thread::spawn(move || {
        for line in BufReader::new(read_half).lines() {
            match line {
                Ok(line) => raw_logs.push(line),
                Err(e) => {
                    eprintln!("Error while reading server output: {}", e);
                    break;
                }
            }
        }
        println!("Connection with the server stoped.");
    });

    Ok(write_half)
}

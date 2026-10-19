use std::{collections::HashMap, sync::mpsc};
use std::sync::mpsc::Sender;

use shared::protocol::{CommandResult, CommandValue};
use crate::protocol::struct_commands::{Command, CommandType};
use crate::protocol::encoder::encode;

pub struct ClientConnections {
    connections: HashMap<String, Sender<String>>,
}

impl ClientConnections {
    pub fn new() -> ClientConnections {
        ClientConnections { connections: HashMap::new() }
    }

    pub fn add(&mut self, username: String, sender: Sender<String>) {
        self.connections.insert(username, sender);
    }

    pub fn remove(&mut self, username: String) {
        self.connections.remove(&username);
    }

    pub fn send_message(&self, username: &String, value: CommandValue) -> Result<(), String>  {
        let to_send = encode(value)?;
        if self.connections.contains_key(username) {
            let _ = self.connections.get(username).unwrap().send(to_send);
        }
        Ok(())
    }

    // pub fn get_tx(&self, name: &str) -> Option<&Sender<String>> {
    //     self.connections.get(name)
    // }

    pub fn handle_connect_quit(
        &mut self,
        mut command: Command,
        is_connect: &mut bool,
        tx: mpsc::Sender<String>,
        username: &mut String,
        quit: &mut bool
        ) -> Result<(), String>{
        let result = match command.command_type {
            CommandType::Connect => {
                self.connect(is_connect, &mut command, tx);
                *username = command.username.clone();
            }
            CommandType::Quit => self.quit(is_connect, command, quit),
            _ => return Err("Error command type for handle command connection".to_string())
        };
        return Ok(result)
    }

    pub fn connect(&mut self, is_connect: &mut bool, command: &mut Command, tx: mpsc::Sender<String>) { 
        self.add(command.username.clone(), tx.clone());
        *is_connect = true;
    }

    pub fn quit(&mut self, is_connect: &mut bool, command: Command, quit: &mut bool) {
        self.remove(command.username.clone());
        *is_connect = false;
        *quit = true;

    }
}
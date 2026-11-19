use std::collections::HashMap;
use std::sync::mpsc::Sender;

use crate::protocol::struct_commands::{Command, CommandType};

pub struct ClientConnections {
    connections: HashMap<String, Sender<String>>,
}

impl Default for ClientConnections {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientConnections {
    pub fn new() -> ClientConnections {
        ClientConnections {
            connections: HashMap::new(),
        }
    }

    pub fn add(&mut self, username: String, sender: Sender<String>) {
        self.connections.insert(username, sender);
    }

    pub fn remove(&mut self, username: String) {
        self.connections.remove(&username);
    }

    pub fn send_event_result(
        &self,
        username: &String,
        message: String,
    ) -> Result<(), String> {
        let _ = self
            .connections
            .get(username)
            .ok_or("Err player unknown from client connections\n")?
            .send(message);
        Ok(())
    }

    pub fn handle_connect_quit(
        &mut self,
        mut command: Command,
        is_connect: &mut bool,
        tx: Sender<String>,
        username: &mut String,
        quit: &mut bool,
    ) -> Result<(), String> {
        match command.command_type {
            CommandType::Connect => {
                self.connect(is_connect, &mut command, tx);
                *username = command.username.clone();
            }
            CommandType::Quit => self.quit(is_connect, command, quit),
            _ => {
                return Err("Error command type for handle command connection"
                    .to_string())
            }
        };
        Ok(())
    }

    pub fn connect(
        &mut self,
        is_connect: &mut bool,
        command: &mut Command,
        tx: Sender<String>,
    ) {
        self.add(command.username.clone(), tx.clone());
        *is_connect = true;
    }

    pub fn quit(
        &mut self,
        is_connect: &mut bool,
        command: Command,
        quit: &mut bool,
    ) {
        self.remove(command.username.clone());
        *is_connect = false;
        *quit = true;
    }
}

use std::collections::HashMap;
use std::sync::mpsc::Sender;

use shared::protocol::ProtocolError;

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

    pub fn remove(&mut self, username: String) -> Option<Sender<String>> {
        let sender = self.connections.remove(&username);
        sender
    }

    pub fn get_sender(&self, username: String) -> Result<Sender<String>, ProtocolError> {
        let tx = self.connections.get(&username).ok_or(ProtocolError::internal("User unknown\n"))?;
        Ok(tx.clone())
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
        tx: Sender<String>,
        username: &mut String,
    ) -> Result<(), String> {
        match command.command_type {
            CommandType::Connect => {
                self.connect(&mut command, tx);
                *username = command.username.clone();
            }
            CommandType::Quit => self.quit(command),
            _ => {
                return Err("Error command type for handle command connection"
                    .to_string())
            }
        };
        Ok(())
    }

    pub fn connect(
        &mut self,
        command: &mut Command,
        tx: Sender<String>,
    ) {
        self.add(command.username.clone(), tx.clone());
    }

    pub fn quit(
        &mut self,
        command: Command,
    ) {
        self.remove(command.username.clone());
    }
}

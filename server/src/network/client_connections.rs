use std::collections::HashMap;
use std::sync::mpsc::Sender;

use shared::protocol::CommandResult;

// use crate::game::world_data::CommandResult;

// use crate::network::client_connections;
// envoyer des messages sans manipuler la connexion TCP sender.send("")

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

    pub fn send_message(&self, username: &String, result: CommandResult) -> Result<(), Box<dyn std::error::Error>>  {
        let to_send = result.create_serv_message();
        let mut message: String = serde_json::to_string(&to_send)?;
        message.push('\n');
        println!("{:?}", self.connections.keys());
        println!("{:?}", username); 
        if self.connections.contains_key(username) {
            println!("test send message");
            let _ = self.connections.get(username).unwrap().send(message);
        }
        Ok(())
    }    
}
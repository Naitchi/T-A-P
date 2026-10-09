use std::collections::HashMap;
use std::sync::mpsc::Sender;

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
}
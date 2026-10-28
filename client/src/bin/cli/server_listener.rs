use crate::app::App;
use client::net::ServerListener;
use std::sync::mpsc::Receiver;

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.connection.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        self.log(&line);
    }
}

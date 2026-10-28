use crate::app::App;
use client::net::ServerListener;
use std::sync::mpsc::Receiver;

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.connection.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        let words = line.split(" ").collect::<Vec<&str>>();
        if !words.is_empty() {
            match words[0] {
                "OK" => self.handle_ok(words),
                "ERR" => self.handle_err(words),
                "EVT" => self.handle_evt(words),
                _ => self.log(&format!(
                    "Error with an message from server: {}. Cannot be interpreted",
                    line
                )),
            }
        }
    }
}

impl App {
    fn handle_err(&mut self, words: Vec<&str>) {
        if words.len() > 2 {
            match words[2] {
                "NAME_IN_USE" => self.log("Name already taken, please retry."),
                _ => self.log(&format!(
                    "Error with an message from server: {}. Cannot be interpreted",
                    words.join(" ")
                )),
            }
        }
    }

    fn handle_ok(&mut self, words: Vec<&str>) {
        if words.len() > 1 {
            match words[1] {
                "bye" => {
                    if self.connection.connected {
                        self.connection.connected = false;
                        self.log("You are now disconnected !")
                    }
                }
                "connected" => {
                    if !self.connection.connected {
                        self.connection.connected = true;
                        self.log("You are now connected. Welcome !")
                    }
                }
                _ => self.log(&format!(
                    "Error with an message from server: {}. Cannot be interpreted",
                    words.join(" ")
                )),
            }
        }
    }

    fn handle_evt(&mut self, words: Vec<&str>) {
        if words.len() > 1 {
            match words[1] {
                "UPDATE" => {
                    /* TODO la il faut que je json serde mon string pour le mettre dans un struct mais le probleme est que je sais pas a l'avance quelle structure ?! */
                }
                _ => self.log(&format!(
                    "Error with an message from server: {}. Cannot be interpreted",
                    words.join(" ")
                )),
            }
        }
    }
}

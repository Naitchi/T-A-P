use crate::app::App;
use client::net::ServerListener;
use shared::protocol::{ServerEvent, ServerMessage};
use std::sync::mpsc::Receiver;

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.connection.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        match ServerMessage::from_response(&line) {
            Some(ServerMessage::Event(ServerEvent::UpdateRoom(room))) => {
                self.data.room = Some(room)
            }
            Some(ServerMessage::Event(ServerEvent::UpdateInventory(
                event,
            ))) => self.data.inventory = Some(event.inventory_view),
            Some(ServerMessage::Event(ServerEvent::UpdateQuests(event))) => {
                self.data.quests = Some(event.quests)
            }
            Some(ServerMessage::Event(ServerEvent::UpdateFight(fight))) => {
                self.update_fight_screen(fight.clone());
                self.data.fight = Some(fight)
            }
            Some(message) => {
                if let Some(text) = message.to_message() {
                    match text.as_str() {
                        "You are connected." => {
                            self.connection.connected = true;
                            self.log(&text);
                        }
                        _ => self.log(&text),
                    }
                }
            }
            None => self.log(&line),
        }
    }
}

use crate::app::App;
use client::net::ServerListener;
use shared::protocol::{
    FightLogAction, InventoryView, Room, ServerEvent, ServerMessage,
};
use shared::struct_fight::Fight;
use std::sync::mpsc::Receiver;

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.connection.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        if line.starts_with("EVT UPDATE_MOVEMENT ")
            || line.starts_with("EVT SERVER PLAYER DISCONNECTED")
        {
            return;
        }
        match ServerMessage::from_response(&line) {
            Some(ServerMessage::Event(ServerEvent::UpdateRoom(room))) => {
                self.data.room = Some(room)
            }
            Some(ServerMessage::Event(ServerEvent::UpdateInventory(
                event,
            ))) => {
                self.data.inventory = Some(event.inventory_view);
                self.refresh_inventory();
            }
            Some(ServerMessage::Event(ServerEvent::UpdateQuests(event))) => {
                self.data.quests = Some(event.quests)
            }
            Some(ServerMessage::Event(ServerEvent::UpdateFight(fight))) => {
                self.update_fight_screen(fight)
            }
            Some(ServerMessage::Event(
                event @ (ServerEvent::PlayerReward(_)
                | ServerEvent::Respawn(_)),
            )) if self.data.fight.is_some() => {
                if let Some(text) = event.to_message() {
                    self.fight_log(&text);
                    self.log(&text);
                }
            }
            Some(ServerMessage::Event(ServerEvent::FightLog(log))) => {
                let fled = matches!(log.action, FightLogAction::Fled);
                if fled && log.actor == self.connection.username {
                    self.data.fight = None;
                    self.log("You fled the fight.");
                } else {
                    self.fight_log(&log.to_message());
                }
            }
            Some(ServerMessage::Response(_)) if self.data.fight.is_some() => {}
            Some(ServerMessage::Response(text))
                if serde_json::from_str::<Fight>(&text).is_ok() => {}
            Some(ServerMessage::Response(text))
                if text.starts_with("USE ") => {}
            Some(ServerMessage::Response(text))
                if serde_json::from_str::<Room>(&text).is_ok() =>
            {
                if let Ok(room) = serde_json::from_str::<Room>(&text) {
                    let message =
                        room.to_message_for(&self.connection.username);
                    self.log(&message);
                }
            }
            Some(ServerMessage::Response(text))
                if serde_json::from_str::<InventoryView>(&text).is_ok() =>
            {
                self.data.inventory = serde_json::from_str(&text).ok();
                self.open_inventory();
            }
            Some(ServerMessage::Err(error)) if self.data.fight.is_some() => {
                self.fight_error(error.to_message());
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

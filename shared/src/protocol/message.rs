use super::{ProtocolError, Room, ServerEvent};

#[derive(Debug)]
pub enum ServerMessage {
    Response(String),
    Event(ServerEvent),
    Err(ProtocolError),
}

impl ServerMessage {
    pub fn from_response(line: &str) -> Option<ServerMessage> {
        if line == "OK" {
            return Some(ServerMessage::Response(String::new()));
        }
        if let Some(text) = line.strip_prefix("OK ") {
            return Some(ServerMessage::Response(text.to_string()));
        } else if line.starts_with("EVT ") {
            return ServerEvent::from_response(line).map(ServerMessage::Event);
        } else if line.starts_with("ERR ") {
            return ProtocolError::from_response(line).map(ServerMessage::Err);
        }
        None
    }

    pub fn to_message(&self) -> Option<String> {
        match self {
            ServerMessage::Response(text) => Some(Self::response_message(text)),
            ServerMessage::Event(event) => event.to_message(),
            ServerMessage::Err(error) => Some(error.to_message().to_string()),
        }
    }

    fn response_message(text: &str) -> String {
        match text.split_once('=') {
            Some(("room", _)) => "You moved to the room".to_string(),
            Some(("taken", _)) => "Item taken.".to_string(),
            Some(("dropped", _)) => "Item dropped.".to_string(),
            Some(("players", count)) => {
                format!("{} players connected.", count)
            }
            Some(("group", name)) => format!("You are in {}'s group.", name),
            _ => match text {
                "connected" => "You are connected.".to_string(),
                _ => {
                    // TODO faire pareil avec une hashmap pour le status quand il sera bon
                    if let Ok([npc, message]) = serde_json::from_str::<[String; 2]>(text) {
                        return format!("{npc}: {message}");
                    } else {
                        match serde_json::from_str::<Room>(text) {
                            Ok(room) => room.to_message(),
                            Err(_) => text.to_string(),
                        }
                    }
                }
            },
        }
    }

    pub fn to_message_gui(&self) -> Option<String> {
        match self {
            ServerMessage::Response(text) => Some(Self::response_message_gui(text)),
            ServerMessage::Event(event) => event.to_message(),
            ServerMessage::Err(error) => Some(error.to_message().to_string()),
        }
    }

    fn response_message_gui(text: &str) -> String {
        match text.split_once('=') {
            Some(("room", _)) => "You moved to the room".to_string(),
            Some(("taken", _)) => "Item taken.".to_string(),
            Some(("dropped", _)) => "Item dropped.".to_string(),
            Some(("players", count)) => {
                format!("{} players connected.", count)
            }
            Some(("group", name)) => format!("You are in {}'s group.", name),
            _ => match text {
                "connected" => "You are connected.".to_string(),
                _ => {
                    // TODO faire pareil avec une hashmap pour le status quand il sera bon
                    if let Ok([npc, message]) = serde_json::from_str::<[String; 2]>(text) {
                        return format!("{npc}: {message}");
                    } else {
                        return "".to_string();
                    }
                }
            },
        }
    }
}

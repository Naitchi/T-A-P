use super::{ProtocolError, QuestsResult, Room, ServerEvent, StatusResult};

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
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
            ServerMessage::Response(text) => {
                Some(Self::response_message(text))
            }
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
                    if let Ok([npc, message]) =
                        serde_json::from_str::<[String; 2]>(text)
                    {
                        format!("{npc}: {message}")
                    } else if let Ok(quests) =
                        serde_json::from_str::<QuestsResult>(text)
                    {
                        quests_message(&quests)
                    } else {
                        if let Ok(room) = serde_json::from_str::<Room>(text) {
                            room.to_message()
                        } else if let Ok(status) =
                            serde_json::from_str::<StatusResult>(text)
                        {
                            status.to_message()
                        } else {
                            text.to_string()
                        }
                    }
                }
            },
        }
    }
}

fn quests_message(quests: &QuestsResult) -> String {
    let mut sections = Vec::new();
    if quests.current_quests.is_empty() {
        sections.push("You have no active quest.".to_string());
    } else {
        sections.push(quest_list("Your quests:", &quests.current_quests));
    }
    if !quests.old_quests.is_empty() {
        sections.push(quest_list("Completed quests:", &quests.old_quests));
    }
    sections.join("\n")
}

fn quest_list(title: &str, quests: &[(String, String, String)]) -> String {
    let lines: Vec<String> = quests
        .iter()
        .map(|(name, description, giver)| {
            format!("- {name} (from {giver}): {description}")
        })
        .collect();
    format!("{title}\n{}", lines.join("\n"))
}

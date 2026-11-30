use std::collections::HashMap;

use super::{InventoryView, Room};
use crate::struct_fight::Fight;
use crate::struct_info_display::InfoDisplay;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub enum CommandValue {
    HelloValue,
    ConnectValue,
    // Error(String),
    LookValue(Room),
    MoveValue(String), //room id
    // InventoryValue(Vec<(String, u32, u32)>),
    InventoryValue(InventoryView),
    TakeValue(String),
    DropValue(String),
    TalkValue(String, String),
    QuestValue(String),
    QuestsValue(Vec<(String, String, String)>), //tableau de quest de la forme (quest_id, quest_description, pnj qui a donne la quete)
    GroupCreateValue(String),
    GroupInviteValue,
    GroupJoinValue(String),
    GroupLeaveValue,
    ChatValue,
    WhoValue(usize),
    QuitValue,
    AttackValue(AttackResult),
    StatusValue(StatusResult),
    FightValue(Fight),
    InfoDisplayValue(InfoDisplay),
    // TryMoveValue((f32, f32)),
    TryMoveValue(String),
    UseValue(String),
    OpenValue,
}

impl CommandValue {
    fn ok_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
        let json = serde_json::to_string(value)?;
        Ok(format!("OK {json}"))
    }

    pub fn to_response(&self) -> Result<String, serde_json::Error> {
        match self {
            CommandValue::HelloValue => Ok("OK hello proto=1".to_string()),
            CommandValue::ChatValue
            | CommandValue::GroupInviteValue
            | CommandValue::GroupLeaveValue => Ok("OK".to_string()),
            CommandValue::ConnectValue => Ok("OK connected".to_string()),
            CommandValue::QuitValue => Ok("OK bye".to_string()),
            CommandValue::MoveValue(value) => Ok(format!("OK room={}", value)),
            CommandValue::TakeValue(value) => Ok(format!("OK taken={}", value)),
            CommandValue::DropValue(value) => Ok(format!("OK dropped={}", value)),
            CommandValue::WhoValue(value) => Ok(format!("OK players={}", value)),
            CommandValue::GroupCreateValue(value) | CommandValue::GroupJoinValue(value) => {
                Ok(format!("OK group={}", value))
            }
            CommandValue::QuestValue(value) => Ok(format!("OK {}", value)),
            CommandValue::LookValue(value) => Self::ok_json(value),
            CommandValue::InventoryValue(value) => Self::ok_json(value),
            CommandValue::QuestsValue(value) => Self::ok_json(value),
            CommandValue::AttackValue(value) => Self::ok_json(value),
            CommandValue::StatusValue(value) => Self::ok_json(value),
            CommandValue::FightValue(value) => Self::ok_json(value),
            // CommandValue::TryMoveValue((x, y)) => Ok(format!("try_move={},{}", x, y)),
            CommandValue::TryMoveValue(value) => Ok(value.to_string()),
            CommandValue::TalkValue(value1, value2) => Self::ok_json(&(value1, value2)),
            CommandValue::InfoDisplayValue(value) => Self::ok_json(value),
            CommandValue::UseValue(value) => Ok(format!("OK USE {}", value)),
            CommandValue::OpenValue => Ok("OK opened".to_string()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttackResult {
    pub attacker_hp: i32,
    pub target_hp: i32,
    pub damage: i32,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResult {
    pub stats: HashMap<String, i32>,
    pub status: String,
}

impl StatusResult {
    pub fn to_message(&self) -> String {
        let hp = self.stats.get("hp").copied().unwrap_or(0);
        let hp_max = self.stats.get("hp_max").copied().unwrap_or(0);
        let mut others: Vec<(&String, &i32)> = self
            .stats
            .iter()
            .filter(|(name, _)| *name != "hp" && *name != "hp_max")
            .collect();
        others.sort();
        let mut parts = vec![
            format!("Status: {}", self.status),
            format!("HP {}/{}", hp, hp_max),
        ];
        parts.extend(others.iter().map(|(name, value)| format!("{name} {value}")));
        parts.join(" | ")
    }
}

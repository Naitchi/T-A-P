use std::collections::HashMap;
use std::fmt::format;

use super::{InventoryView, Room};
use crate::struct_fight::Fight;
use crate::struct_info_display::InfoDisplay;
use serde::Serialize;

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
    UseValue(String),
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
            CommandValue::TakeValue(value) => {
                Ok(format!("OK taken={}", value))
            }
            CommandValue::DropValue(value) => {
                Ok(format!("OK dropped={}", value))
            }
            CommandValue::WhoValue(value) => {
                Ok(format!("OK players={}", value))
            }
            CommandValue::GroupCreateValue(value)
            | CommandValue::GroupJoinValue(value) => {
                Ok(format!("OK group={}", value))
            }
            CommandValue::QuestValue(value) => Ok(format!("OK {}", value)),
            CommandValue::LookValue(value) => Self::ok_json(value),
            CommandValue::InventoryValue(value) => Self::ok_json(value),
            CommandValue::QuestsValue(value) => Self::ok_json(value),
            CommandValue::AttackValue(value) => Self::ok_json(value),
            CommandValue::StatusValue(value) => Self::ok_json(value),
            CommandValue::FightValue(value) => Self::ok_json(value),
            CommandValue::TalkValue(value1, value2) => {
                Self::ok_json(&(value1, value2))
            }
            CommandValue::InfoDisplayValue(value) => Self::ok_json(value), 
            CommandValue::UseValue(value) => Ok(format!("OK USE {}",value))
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AttackResult {
    pub attacker_hp: i32,
    pub target_hp: i32,
    pub damage: i32,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct StatusResult {
    pub stats: HashMap<String, i32>,
    pub status: String,
}

use shared::protocol::{AttackResult, CommandValue, InventoryView, Room, StatusResult};
use shared::struct_fight::Fight;
use shared::struct_info_display::InfoDisplay;
use std::result::Result;

// note: Traiter les Err() CommandResult en amont et envoyer seulement les Ok(CommandValue)
//      a encode.
pub fn encode_result(cmd_value: CommandValue) -> Result<String, String> {
    let message = match cmd_value {
        CommandValue::ConnectValue => Ok("OK connected\n".to_string()),
        CommandValue::LookValue(value) => encode_look(value),
        CommandValue::MoveValue(value) => encode_move(value),
        CommandValue::InventoryValue(value) => encode_inventory(value),
        CommandValue::TalkValue(s1, s2) => encode_talk((s1, s2)),
        CommandValue::GroupCreateValue(value) => encode_group_a(value),
        CommandValue::GroupInviteValue(value) => Ok(value),
        CommandValue::GroupJoinValue(value) => encode_group_a(value),
        CommandValue::GroupLeaveValue(value) => Ok(value),
        CommandValue::TakeValue(value) => encode_take(value),
        CommandValue::DropValue(value) => encode_drop(value),
        CommandValue::QuitValue => Ok("OK bye\n".to_string()),
        CommandValue::GameError(value) => Ok(value),
        CommandValue::QuestValue(s1, s2) => encode_quest(s1, s2),
        CommandValue::QuestsValue(value) => encode_quests(&value),
        CommandValue::ChatValue(value) => Ok(value),
        CommandValue::AttackValue(value) => encode_attack(value),
        CommandValue::FightValue(value) => encode_fight(value),
        CommandValue::StatusValue(value) => encode_status(value),
        CommandValue::InfoDisplayValue(value) => encode_info_display(value)
        // _ => Err("Err command value unknown".to_string())
    };
    match message {
        Ok(msg) => return Ok(msg),
        Err(error) => return Err(error)
    }
}

fn encode_info_display(value: InfoDisplay) -> Result<String, String> {
    let info = serde_json::to_string(&value)
    .map_err(|e| e.to_string())?;
    let message = format!("OK {}\n", info);
    Ok(message)
}

fn encode_status(value: StatusResult) -> Result<String, String> {
    let status = serde_json::to_string(&value)
    .map_err(|e| e.to_string())?;
    let mut message = "OK ".to_string() + &status;
    message += "\n";
    Ok(message)
}

fn encode_fight(value: Fight) -> Result<String, String> {
    let fight = serde_json::to_string(&value)
    .map_err(|e| e.to_string())?;
    let mut message = "OK ".to_string() + &fight;
    message += "\n";
    Ok(message)
}

fn encode_attack(value: AttackResult) -> Result<String, String> {
    let attack= serde_json::to_string(&value)
    .map_err(|e| e.to_string())?;
    let mut message = "OK " .to_string() + &attack;
    message += "\n";
    Ok(message)
}

fn encode_quests(value: &[(String, String, String)]) -> Result<String, String> {
    let value_str = serde_json::to_string(value)
        .map_err(|e| e.to_string())?;

    Ok(format!("OK {}\n", value_str))
}

fn encode_quest(_: String, s2: String) -> Result<String, String> {
    let message = format!("OK {}\n", s2);
    return Ok(message)
}

fn encode_drop(value: String) -> Result<String, String> {
    let mut message = "OK dropped=".to_string();
    message = message + &value + "\n";
    return Ok(message)
}

fn encode_take(value: String) -> Result<String, String> {
    return Ok(value)
}

// fn encode_group_b(value: String) -> Result<String, String> {
//     return Ok(value)
// }

fn encode_group_a(value: String) -> Result<String, String> {
    // let mut message = "OK group=".to_string();
    // message = message + &value + "\n";
    return Ok(value)
}

fn encode_talk(value: (String, String)) -> Result<String, String> {
    let mut message = "OK ".to_string();
    let talk = serde_json::to_string(&value)
            .map_err(|e| e.to_string())?;
    message = message + &talk + "\n";
    return Ok(message)
}

fn encode_inventory(value: InventoryView) -> Result<String, String>{
    let mut message = "OK ".to_string();
    let inventory = serde_json::to_string(&value)
            .map_err(|e| e.to_string())?;
    message = message + &inventory + "\n";
    return Ok(message)
}

fn encode_move(value: String) -> Result<String, String> {
    let mut message = "OK room=".to_string();
    // let room = serde_json::to_string(&value)
            // .map_err(|e| e.to_string())?;
    // message = message + &room;
    message = message + &value;
    message = message + "\n";
    return Ok(message)
}

fn encode_look(value: Room) -> Result<String, String> {
    let mut message = "OK ".to_string();
    let room_json = serde_json::to_string(&value)
    .map_err(|e| e.to_string())?;
    message = message + &room_json + "\n";
    return Ok(message)
}

// fn encode_connect() -> Result<String, String> {
//     return Ok("OK connected\n".to_string())
// }



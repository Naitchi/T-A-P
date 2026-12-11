use crate::game::{
    struct_item::ItemType,
    struct_world_config::{QuestType, WorldConfig},
};
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::protocol::ProtocolError;
use std::{fs::File, io::BufReader};

pub fn load_world_config() -> Result<WorldConfig, ProtocolError> {
    let file = File::open("server/config/world.yaml")
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    let reader = BufReader::new(file);

    let config: WorldConfig = yaml_serde::from_reader(reader)
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    if let Err(error) = check_world_conf(&config) {
        log(
            Level::Error,
            "nok_parsing_validation",
            json!({"parsing": "NOK", "error": format!("{:#?}", error)}),
        );
        return Err(error);
    } else {
        log(
            Level::Info,
            "ok_parsing_validation",
            json!({"parsing": "OK"}),
        );
        return Ok(config);
    }
}

pub fn get_oposit_dir(dir: &str) -> Result<String, ProtocolError> {
    let oposit = match dir {
        "east" => "west",
        "west" => "east",
        "north" => "south",
        "south" => "north",
        _ => {
            return Err(ProtocolError::internal(&format!(
                "Direction exit unknown {}",
                dir
            )))
        }
    };
    Ok(oposit.to_string())
}

pub fn check_world_conf(wc: &WorldConfig) -> Result<(), ProtocolError> {
    let _ = check_locations(wc)?;
    let _ = check_quests(wc)?;
    let _ = check_item(wc)?;
    let _ = check_npc(wc)?;
    Ok(())
}

pub fn check_npc(wc: &WorldConfig) -> Result<(), ProtocolError> {
    for (_, npc) in wc.npcs.clone() {
        if npc.quest != "" {
            let _ = wc
                .quests
                .get(&npc.quest.clone())
                .ok_or(ProtocolError::internal(&format!(
                    "Error quest {} from npc {}, unknown",
                    npc.quest.clone(),
                    npc.name
                )))?;
        }
    }
    Ok(())
}

pub fn check_item(wc: &WorldConfig) -> Result<(), ProtocolError> {
    for (item_key, item) in wc.items.iter() {
        match item.item_type.clone() {
            ItemType::Special(tmp) => {
                for quest in tmp.quest_id.clone() {
                    let _ = wc
                        .quests
                        .get(&quest)
                        .ok_or(ProtocolError::internal(&format!(
                            "Error parsing, quest {} unknown for special item {}",
                            quest, item_key
                        )))?;
                }
            }
            _ => continue,
        }
    }
    Ok(())
}

pub fn check_quests(wc: &WorldConfig) -> Result<(), ProtocolError> {
    for (key_quest, quest) in wc.quests.iter() {
        match quest.quest_type.clone() {
            QuestType::Harvest(tmp) => {
                for requierement in tmp.harvest.clone() {
                    let _ = wc
                        .items
                        .get(&requierement.name)
                        .ok_or(ProtocolError::internal(&format!(
                            "Error, item from quest ({}) requierement unknown: {}",
                            key_quest, &requierement.name
                        )))?;
                }
            }
            QuestType::Kill(tmp) => {
                for requierement in tmp.kill.clone() {
                    let _ = wc
                        .npcs
                        .get(&requierement.name)
                        .ok_or(ProtocolError::internal(&format!(
                            "Error, npc from quest ({}) requierement unknown: {}",
                            key_quest, &requierement.name
                        )))?;
                }
            }
        }
    }
    Ok(())
}

pub fn check_locations(wc: &WorldConfig) -> Result<(), ProtocolError> {
    let _ = wc
        .world
        .locations
        .get("start")
        .ok_or(ProtocolError::internal("Missing location 'start'"))?;

    for (key_loc, loc) in wc.world.locations.iter() {
        for spawn in loc.spawns.clone() {
            let _ = wc
                .npcs
                .get(&spawn.npc_type)
                .ok_or(ProtocolError::internal(&format!(
                    "Error during parsing world config, npc type {} unkown",
                    spawn.npc_type
                )))?;
        }
        for (dir, key_loc_exit) in loc.exits.clone() {
            let oposit_dir = get_oposit_dir(dir.as_str())?;
            let exit_loc = wc
                .world
                .locations
                .get(&key_loc_exit)
                .ok_or(ProtocolError::internal(&format!(
                    "Exit location with key {} not found",
                    key_loc_exit
                )))?;
            let key_actual_loc = exit_loc
                .exits
                .get(&oposit_dir)
                .ok_or(ProtocolError::internal(&format!(
                    "Error exits from {} and {} do not match",
                    key_loc, key_loc_exit
                )))?;
            if key_actual_loc != key_loc {
                return Err(ProtocolError::internal(&format!(
                    "Error exits from {} and {} do not match",
                    key_loc, key_loc_exit
                )));
            }
        }
    }
    Ok(())
}

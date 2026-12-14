use std::collections::HashMap;

use super::super::struct_fight::Fight;
use super::{InventoryView, QuestsView, Room};
use crate::entity_state::EntityState;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Événement qui peut être envoyé par le server
#[derive(Debug, Serialize)]
pub struct PlayerMoveRoom {
    pub player_name: String,
    pub from_room: Uuid,
    pub to_room: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct PlayerInitFight {
    pub player_name: String,
    pub players_in_room: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PlayerJoinFight {
    pub player_name: String,  // player who join the fight
    pub players: Vec<String>, // other player already in fight
}

#[derive(Debug, Serialize, Deserialize)]
pub enum FightResultEnum {
    Win,
    Lose,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FightResult {
    pub player_name: String,
    pub result: FightResultEnum,
    pub reward: Vec<String>,
    pub quests_advancement: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FightLogAction {
    Hit {
        target: String,
        damage: i32,
    },
    Effect {
        target: String,
        effect: String,
        stat: String,
        amount: i32,
        turns: u32,
    },
    EffectTick {
        effect: String,
        amount: i32,
    },
    EffectEnded {
        effect: String,
    },
    UseItem {
        item: String,
        target: String,
        #[serde(default)]
        changes: Vec<(String, i32)>,
    },
    Equip {
        item: String,
        #[serde(default)]
        changes: Vec<(String, i32)>,
    },
    Unequip {
        item: String,
        #[serde(default)]
        changes: Vec<(String, i32)>,
    },
    Death,
    Fled,
    FleeFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FightLog {
    #[serde(skip)]
    pub players: Vec<String>,
    pub actor: String,
    pub action: FightLogAction,
}

impl FightLog {
    pub fn to_message(&self) -> String {
        match &self.action {
            FightLogAction::Hit { target, damage } => {
                format!(
                    "{} hits {} for {} damage.",
                    self.actor, target, damage
                )
            }
            FightLogAction::Effect {
                target,
                effect,
                stat,
                amount,
                turns,
            } if stat == "hp" => format!(
                "{} puts {} on {}: {:+} HP per turn for {} turns.",
                self.actor, effect, target, amount, turns
            ),
            FightLogAction::Effect {
                target,
                effect,
                stat,
                amount,
                turns,
            } => format!(
                "{} puts {} on {}: {} {:+} for {} turns.",
                self.actor, effect, target, stat, amount, turns
            ),
            FightLogAction::EffectTick { effect, amount } if *amount < 0 => {
                format!(
                    "{} takes {} damage from {}.",
                    self.actor, -amount, effect
                )
            }
            FightLogAction::EffectTick { effect, amount } => {
                format!(
                    "{} recovers {} HP from {}.",
                    self.actor, amount, effect
                )
            }
            FightLogAction::EffectEnded { effect } => {
                format!("{} is no longer affected by {}.", self.actor, effect)
            }
            FightLogAction::UseItem {
                item,
                target,
                changes,
            } if *target == self.actor => {
                format!(
                    "{} uses {}{}.",
                    self.actor,
                    item,
                    changes_text(changes)
                )
            }
            FightLogAction::UseItem {
                item,
                target,
                changes,
            } => format!(
                "{} uses {} on {}{}.",
                self.actor,
                item,
                target,
                changes_text(changes)
            ),
            FightLogAction::Equip { item, changes } => {
                format!(
                    "{} equips {}{}.",
                    self.actor,
                    item,
                    changes_text(changes)
                )
            }
            FightLogAction::Unequip { item, changes } => {
                format!(
                    "{} unequips {}{}.",
                    self.actor,
                    item,
                    changes_text(changes)
                )
            }
            FightLogAction::Death => format!("{} died.", self.actor),
            FightLogAction::Fled => format!("{} fled the fight.", self.actor),
            FightLogAction::FleeFailed => {
                format!("{} failed to flee.", self.actor)
            }
        }
    }
}

fn changes_text(changes: &[(String, i32)]) -> String {
    if changes.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = changes
        .iter()
        .map(|(stat, amount)| {
            if stat == "hp" {
                if *amount < -2000000 {
                    "TARGET'S HP OVERFLOWED, NOW ALMOST DEAD !".to_string()
                } else {
                    format!("{:+} HP", amount)
                }
            } else {
                format!("{} {:+}", stat, amount)
            }
        })
        .collect();
    format!(" ({})", parts.join(", "))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlayerRespawn {
    pub player_name: String,
    pub room: String,
    pub hp: i32,
}

#[derive(Debug, Serialize)]
pub struct ChatMessage {
    pub from: String,
    pub to: String,
    pub scope: String,
    pub message: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct GroupInvite {
    pub group_name: String,
    pub from_name: String,
    pub to_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupLeave {
    pub group_name: String,
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupJoin {
    pub group_name: String,
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupUpdateLeader {
    pub group_name: String,
}

#[derive(Debug, Serialize)]
pub struct UpdateInventory {
    pub player_name: String,
    pub inventory_view: InventoryView,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateMovement {
    pub status: bool,
    pub player_name: String,
    pub player_coord: (f32, f32),
    pub players_in_room: Vec<String>,
    pub player_flip: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityEquipement {
    pub entity_name: String,
    pub equipement: HashMap<String, Option<Uuid>>,
    pub players_in_room: Vec<String>,
}
#[derive(Debug, Serialize)]
pub enum ServerEvent {
    RoomEnter(PlayerMoveRoom),
    RoomLeave(PlayerMoveRoom),
    GroupInvite(GroupInvite),
    GroupInvited(GroupInvite),
    GroupLeave(GroupLeave),
    GroupJoin(GroupJoin),
    GroupNewLeader(GroupUpdateLeader),
    UpdateRoom(Room),
    UpdateInventory(UpdateInventory),
    Chat(ChatMessage),
    InitFight(PlayerInitFight),
    JoinFight(PlayerJoinFight),
    UpdateFight(Fight),
    PlayerReward(FightResult),
    FightLog(FightLog),
    ItemUsed(FightLog),
    Respawn(PlayerRespawn),
    UpdateQuests(QuestsView),
    UpdatePlayerEquipement(EntityEquipement),
    UpdatePlayerState(EntityState),
    UpdatePlayerMovement(UpdateMovement),
}

impl ServerEvent {
    pub fn to_message(&self) -> Option<String> {
        match self {
            ServerEvent::RoomEnter(event) => {
                Some(format!("{} entered the room.", event.player_name))
            }
            ServerEvent::RoomLeave(event) => {
                Some(format!("{} left the room.", event.player_name))
            }
            ServerEvent::Chat(event) => Some(format!(
                "[{}] {}: {}",
                event.scope, event.from, event.message
            )),
            ServerEvent::GroupInvite(event) => Some(format!(
                "{} invited you to their group.",
                event.group_name
            )),
            ServerEvent::GroupInvited(event) => {
                Some(format!("{} was invited to the group.", event.to_name))
            }
            ServerEvent::GroupJoin(event) => {
                Some(format!("{} joined the group.", event.player_name))
            }
            ServerEvent::GroupLeave(event) => {
                Some(format!("{} left the group.", event.player_name))
            }
            ServerEvent::GroupNewLeader(event) => {
                Some(format!("{} is the new group leader.", event.group_name))
            }
            ServerEvent::InitFight(event) => {
                Some(format!("{} started a fight.", event.player_name))
            }
            ServerEvent::JoinFight(event) => {
                Some(format!("{} joined the fight.", event.player_name))
            }
            ServerEvent::PlayerReward(event) => Some(match event.result {
                FightResultEnum::Win if event.reward.is_empty() => {
                    "You won the fight.".to_string()
                }
                FightResultEnum::Win => {
                    format!(
                        "You won the fight and got: {}.",
                        event.reward.join(", ")
                    )
                }
                FightResultEnum::Lose => "You lost the fight.".to_string(),
            }),
            ServerEvent::FightLog(event) | ServerEvent::ItemUsed(event) => {
                Some(event.to_message())
            }
            ServerEvent::Respawn(event) => Some(format!(
                "You respawned in {} with {} HP.",
                event.room, event.hp
            )),
            _ => None,
        }
    }

    pub fn from_response(line: &str) -> Option<ServerEvent> {
        if let Some(rest) = line.strip_prefix("EVT UPDATE ") {
            return match rest.split_once("=")? {
                ("state", json) => Some(ServerEvent::UpdatePlayerState(
                    serde_json::from_str(json).ok()?,
                )),
                ("room", json) => Some(ServerEvent::UpdateRoom(
                    serde_json::from_str(json).ok()?,
                )),
                ("fight", json) => Some(ServerEvent::UpdateFight(
                    serde_json::from_str(json).ok()?,
                )),
                ("quests", json) => Some(ServerEvent::UpdateQuests(
                    serde_json::from_str(json).ok()?,
                )),
                ("inventory", json) => {
                    Some(ServerEvent::UpdateInventory(UpdateInventory {
                        player_name: String::new(),
                        inventory_view: serde_json::from_str(json).ok()?,
                    }))
                }
                ("equipement", json) => {
                    Some(ServerEvent::UpdatePlayerEquipement(
                        serde_json::from_str(json).ok()?,
                    ))
                }
                _ => None,
            };
        }
        if let Some(rest) = line.strip_prefix("EVT FIGHT REWARD ") {
            return Some(ServerEvent::PlayerReward(
                serde_json::from_str(rest).ok()?,
            ));
        }
        if let Some(rest) = line.strip_prefix("EVT PLAYER RESPAWN ") {
            return Some(ServerEvent::Respawn(
                serde_json::from_str(rest).ok()?,
            ));
        }
        if let Some(rest) = line.strip_prefix("EVT ITEM USED ") {
            return Some(ServerEvent::ItemUsed(
                serde_json::from_str(rest).ok()?,
            ));
        }
        if let Some(rest) = line.strip_prefix("EVT FIGHT LOG ") {
            return Some(ServerEvent::FightLog(
                serde_json::from_str(rest).ok()?,
            ));
        }
        if let Some(rest) = line.strip_prefix("EVT UPDATE_MOVEMENT ") {
            return Some(ServerEvent::UpdatePlayerMovement(
                serde_json::from_str(rest).ok()?,
            ));
        }
        let words: Vec<&str> = line.splitn(5, ' ').collect();
        match words.as_slice() {
            ["EVT", "ROOM", "PRESENCE", "ENTER", name] => {
                Some(ServerEvent::RoomEnter(PlayerMoveRoom {
                    player_name: name.to_string(),
                    from_room: Uuid::nil(),
                    to_room: Some(Uuid::nil()),
                }))
            }
            ["EVT", "ROOM", "PRESENCE", "LEAVE", name] => {
                Some(ServerEvent::RoomLeave(PlayerMoveRoom {
                    player_name: name.to_string(),
                    from_room: Uuid::nil(),
                    to_room: Some(Uuid::nil()),
                }))
            }
            ["EVT", scope, "CHAT", from, message] => {
                Some(ServerEvent::Chat(ChatMessage {
                    from: from.to_string(),
                    to: String::new(),
                    scope: scope.to_string(),
                    message: message.to_string(),
                }))
            }
            ["EVT", "GROUP", "INVITE", name] => {
                Some(ServerEvent::GroupInvite(GroupInvite {
                    group_name: name.to_string(),
                    from_name: String::new(),
                    to_name: String::new(),
                }))
            }
            ["EVT", "GROUP", "INVITED", name] => {
                Some(ServerEvent::GroupInvited(GroupInvite {
                    group_name: String::new(),
                    from_name: String::new(),
                    to_name: name.to_string(),
                }))
            }
            ["EVT", "GROUP", "JOIN", name] => {
                Some(ServerEvent::GroupJoin(GroupJoin {
                    group_name: String::new(),
                    player_name: name.to_string(),
                }))
            }
            ["EVT", "GROUP", "LEAVE", name] => {
                Some(ServerEvent::GroupLeave(GroupLeave {
                    group_name: String::new(),
                    player_name: name.to_string(),
                }))
            }
            ["EVT", "GROUP", "LEADER", name] => {
                Some(ServerEvent::GroupNewLeader(GroupUpdateLeader {
                    group_name: name.to_string(),
                }))
            }
            ["EVT", "FIGHT", "INIT", name] => {
                Some(ServerEvent::InitFight(PlayerInitFight {
                    player_name: name.to_string(),
                    players_in_room: vec![],
                }))
            }
            ["EVT", "FIGHT", "JOIN", name] => {
                Some(ServerEvent::JoinFight(PlayerJoinFight {
                    player_name: name.to_string(),
                    players: vec![],
                }))
            }
            _ => None,
        }
    }

    pub fn to_response(&self) -> Result<String, serde_json::Error> {
        match self {
            ServerEvent::RoomEnter(event) => {
                Ok(format!("EVT ROOM PRESENCE ENTER {}", event.player_name))
            }
            ServerEvent::RoomLeave(event) => {
                Ok(format!("EVT ROOM PRESENCE LEAVE {}", event.player_name))
            }
            ServerEvent::Chat(event) => Ok(format!(
                "EVT {} CHAT {} {}",
                event.scope, event.from, event.message
            )),
            ServerEvent::UpdatePlayerEquipement(event) => Ok(format!(
                "EVT UPDATE equipement={}",
                serde_json::to_string(event)?
            )),
            ServerEvent::GroupInvite(event) => {
                Ok(format!("EVT GROUP INVITE {}", event.group_name))
            }
            ServerEvent::GroupInvited(event) => {
                Ok(format!("EVT GROUP INVITED {}", event.to_name))
            }
            ServerEvent::GroupJoin(event) => {
                Ok(format!("EVT GROUP JOIN {}", event.player_name))
            }
            ServerEvent::GroupLeave(event) => {
                Ok(format!("EVT GROUP LEAVE {}", event.player_name))
            }
            ServerEvent::GroupNewLeader(event) => {
                Ok(format!("EVT GROUP LEADER {}", event.group_name))
            }
            ServerEvent::InitFight(event) => {
                Ok(format!("EVT FIGHT INIT {}", event.player_name))
            }
            ServerEvent::JoinFight(event) => {
                Ok(format!("EVT FIGHT JOIN {}", event.player_name))
            }
            ServerEvent::UpdateRoom(event) => Ok(format!(
                "EVT UPDATE room={}",
                serde_json::to_string(event)?
            )),
            ServerEvent::UpdateInventory(event) => Ok(format!(
                "EVT UPDATE inventory={}",
                serde_json::to_string(&event.inventory_view)?
            )),
            ServerEvent::UpdateQuests(event) => Ok(format!(
                "EVT UPDATE quests={}",
                serde_json::to_string(event)?
            )),
            ServerEvent::UpdateFight(event) => Ok(format!(
                "EVT UPDATE fight={}",
                serde_json::to_string(event)?
            )),
            ServerEvent::UpdatePlayerState(event) => Ok(format!(
                "EVT UPDATE state={}",
                serde_json::to_string(event)?
            )),
            ServerEvent::PlayerReward(event) => Ok(format!(
                "EVT FIGHT REWARD {}",
                serde_json::to_string(event)?
            )),
            ServerEvent::FightLog(event) => {
                Ok(format!("EVT FIGHT LOG {}", serde_json::to_string(event)?))
            }
            ServerEvent::ItemUsed(event) => {
                Ok(format!("EVT ITEM USED {}", serde_json::to_string(event)?))
            }
            ServerEvent::Respawn(event) => Ok(format!(
                "EVT PLAYER RESPAWN {}",
                serde_json::to_string(event)?
            )),
            ServerEvent::UpdatePlayerMovement(event) => Ok(format!(
                "EVT UPDATE_MOVEMENT {}",
                serde_json::to_string(event)?
            )), // ServerEvent::Disconnected(event) => {
                //     let players_name = self.
                // }
        }
    }
}

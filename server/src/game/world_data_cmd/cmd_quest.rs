use std::collections::HashMap;

use super::super::struct_world_data::WorldData;
use crate::{
    game::{
        struct_item::Item,
        struct_player::Entity,
        struct_world_config::{generate_uuid, QuestRequirements, QuestType, Reward},
        trait_view::View,
    },
    protocol::struct_commands::Command,
    utils::logger::{log, Level},
};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError, QuestsView, ServerEvent};
use uuid::Uuid;

impl WorldData {
    pub fn cmd_quest(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() == 2 {
            return self.cmd_quest_complete(command, 1);
        }

        let pnj_id =
            Uuid::parse_str(&command.parameters[0]).map_err(|_| ProtocolError::NpcNotFound)?;
        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Err player unknown\n"))?;
        let pnj: &Entity = self
            .pnj_state
            .get(&pnj_id)
            .ok_or(ProtocolError::NpcNotFound)?;
        let (quest, _) = &self.get_pnj_quest(pnj.get_npc_type())?;

        if player.have_this_quest(quest) {
            return self.cmd_quest_complete(command, 0);
        }

        let location_id = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .get_location_id();

        if pnj.get_location_id() != location_id {
            return Err(ProtocolError::NpcNotFound);
        }
        let result = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .add_quest(quest.clone())?;
        log(
            Level::Info,
            "quest_accepted",
            json!({ "player": command.username, "npc": pnj_id, "quest": quest.id }),
        );
        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Err player unknown\n"))?;
        let mut tmp = Vec::new();
        for (_, q) in player.get_active_quests() {
            let q_view = q.get_view();
            tmp.push(q_view);
        }
        let event = QuestsView {
            player_name: command.username.clone(),
            quests: tmp,
        };
        let events = vec![ServerEvent::UpdateQuests(event)];
        Ok((CommandValue::QuestValue(result.clone()), Some(events)))
    }

    pub fn cmd_quest_complete(
        &mut self,
        command: &mut Command,
        id_index: usize,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let pnj_id = Uuid::parse_str(&command.parameters[id_index])
            .map_err(|_| ProtocolError::NpcNotFound)?;
        let location_id = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .get_location_id();
        let pnj = self
            .pnj_state
            .get(&pnj_id)
            .ok_or(ProtocolError::NpcNotFound)?;
        if pnj.get_location_id() != location_id {
            return Err(ProtocolError::NpcNotFound);
        }
        let pnj_name = pnj.get_name();
        let mut reward_message = "".to_string();
        let (quest, _) = &self.get_pnj_quest(pnj.get_npc_type())?;
        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?;
        let (completed, status_message, removing): (bool, String, Option<Vec<QuestRequirements>>);
        if !player.have_this_quest(quest) {
            (completed, status_message, removing) =
                (false, "You don't have this quest !".to_string(), None);
        } else {
            (completed, status_message, removing) = match quest.quest_type.clone() {
                QuestType::Kill(kill_quest) => kill_quest.complete(player.get_kills()),
                QuestType::Harvest(harvest_quest) => {
                    let mut items_name: Vec<String> = vec![];
                    for id in player.get_inventory().items.iter() {
                        let x = self.get_item(id);
                        if let Ok(item) = x {
                            if let Some(item_key) = self.dict_item_name_key.get(&item.name) {
                                items_name.push(item_key.to_string())
                            }
                        }
                    }
                    harvest_quest.complete(items_name)
                }
            };
        }
        let mut actual_player_quest = Vec::new();
        for (_, q) in player.get_active_quests() {
            let q_view = q.get_view();
            actual_player_quest.push(q_view);
        }
        if completed {
            if let Some(items_to_remove) = removing {
                self.remove_items(command, items_to_remove)?;
            }
            reward_message = self.reward_player(command, quest.sucess.rewards.clone())?;
            let player = self
                .players_state
                .get_mut(&command.username)
                .ok_or(ProtocolError::internal("Error username unknown."))?;
            player.finish_quest(quest);
            actual_player_quest = Vec::new();
            for (_, q) in player.get_active_quests() {
                let q_view = q.get_view();
                actual_player_quest.push(q_view);
            }
        }
        let mut events = Vec::new();
        let event_update_inventory = self.update_inventory(&command.username.clone())?;
        let event_update_quest = QuestsView {
            player_name: command.username.clone(),
            quests: actual_player_quest,
        };
        events.push(event_update_inventory);
        events.push(ServerEvent::UpdateQuests(event_update_quest));
        Ok((
            CommandValue::TalkValue(pnj_name, format!("{} {}", status_message, reward_message)),
            Some(events),
        ))
    }

    fn reward_player(
        &mut self,
        command: &mut Command,
        rewards: Vec<Reward>,
    ) -> Result<String, ProtocolError> {
        let mut item_ids = Vec::new();
        let mut message = String::new();

        for reward in rewards.iter() {
            if let Some(item_template) = self.world_config.items.get(&reward.name) {
                for _ in 0..reward.qtt {
                    let item = Item {
                        id: generate_uuid(),
                        name: item_template.name.clone(),
                        description: item_template.description.clone(),
                        cost: item_template.cost,
                        item_type: item_template.item_type.clone(),
                        pos: item_template.pos,
                    };
                    self.items_state.insert(item.id, item.clone());
                    item_ids.push(item.id);
                }
                if !message.is_empty() {
                    message.push_str(", ");
                }
                let text = format!("{} x{}", reward.name, reward.qtt);

                message.push_str(&text);
            }
        }
        let player = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?;
        for item_id in item_ids {
            player.get_mut_inventory().add_item(item_id);
        }
        if !message.is_empty() {
            message.insert_str(0, "Reward: ");
        }
        Ok(message)
    }

    fn remove_items(
        &mut self,
        command: &mut Command,
        items_to_remove: Vec<QuestRequirements>,
    ) -> Result<(), ProtocolError> {
        let player_inventory = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .get_inventory()
            .items
            .clone();
        let mut inventory_translated: HashMap<Uuid, String> = HashMap::new();

        for id in player_inventory {
            if let Ok(item) = self.get_item(&id) {
                inventory_translated.insert(id, item.name.clone());
            }
        }
        let mut ids_to_remove: Vec<Uuid> = Vec::new();
        for requirement in &items_to_remove {
            let mut count = 0;
            for (id, name) in &inventory_translated {
                if let Some(key_item) = self.dict_item_name_key.get(name) {
                    if key_item == &requirement.name
                        && !ids_to_remove.contains(id)
                        && count < requirement.qtt
                    {
                        ids_to_remove.push(*id);
                        count += 1;
                    }
                }
            }
            if count < requirement.qtt {
                return Err(ProtocolError::internal(
                    "Not enough items to complete quest",
                ));
            }
        }
        let player = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?;
        for id in ids_to_remove {
            player.get_mut_inventory().remove_item(id)?;
        }
        Ok(())
    }
}

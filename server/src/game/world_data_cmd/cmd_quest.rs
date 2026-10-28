use super::super::struct_world_data::WorldData;
use crate::{game::trait_view::View, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, QuestsView, ServerEvent};

impl WorldData {
    pub fn cmd_quest(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 1 {
            return Err("Error parameter for cmd QUEST: expected 1 argument".to_string());
        }
        let pnj_id = command.parameters[0].clone();
        let location_id = self
            .players_state
            .get(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .get_location_id();
        let location = self
            .world_config
            .world
            .locations
            .get(&location_id)
            .ok_or_else(|| "Error player location unknown.".to_string())?;
        if !location.spawns.iter().any(|pnj| pnj.npc_type == pnj_id) {
            return Err(format!("Error entity {} not in room", pnj_id));
        }
        let (quest, quest_id) = &self.get_pnj_quest(pnj_id.clone())?;
        let quest_description = quest.description.clone();
        let result = self
            .players_state
            .get_mut(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .add_quest(quest.clone());
        let player = self
            .players_state
            .get(&command.username)
            .ok_or("Err player unknown\n")?;

        let mut tmp = Vec::new();
        for (_, q) in player.get_active_quests() {
            let q_view = q.get_view();
            tmp.push(q_view);
        }
        let event = QuestsView {
            player_name: command.username.clone(),
            quests: tmp,
        };
        let events = vec![ServerEvent::EventUpdateQuests(event)];
        Ok((
            CommandValue::QuestValue(pnj_id, result.clone()),
            Some(events),
        ))
    }
}

use super::super::struct_world_data::WorldData;
use crate::{
    game::trait_view::View,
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
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let pnj_id =
            Uuid::parse_str(&command.parameters[0]).map_err(|_| ProtocolError::NpcNotFound)?;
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
        let (quest, _) = &self.get_pnj_quest(pnj.get_npc_type())?;
        // let quest_description = quest.description.clone();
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
}

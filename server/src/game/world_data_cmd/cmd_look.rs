use super::super::struct_world_data::WorldData;
use crate::game::trait_view::View;
use crate::protocol::struct_commands::Command;
use shared::entity_state::EntityState;
use shared::protocol::Room;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_look(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
            return Err(ProtocolError::InvalidArguments);
        }
        if command.username.is_empty() {
            return Err(ProtocolError::internal("Error username unknown.\n"));
        }
        let player = self.get_entity(&command.username)?;
        let player_loc_id = player.get_location_id();
        let loc = self.get_location(&player_loc_id)?;
        let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
        let players_in = loc.players_name.clone();

        for name in players_in.clone() {
            let entity_player = self.get_entity(&name)?;
            players_coord.push((name.clone(), entity_player.get_coord()));
        }
        let mut items_view = Vec::new();
        for item_id in loc.items.clone() {
            let item = self.get_item(&item_id)?;
            let item_view = item.get_view();
            items_view.push(item_view);
        }
        let mut npcs_view = Vec::new();
        for npc_id in loc.npcs_id.clone() {
            let npc_id_str = String::from(npc_id.clone());
            let npc_view = self.get_entity_state(&npc_id_str)?;
            npcs_view.push(npc_view);
        }
        let players_fight = self.get_players_fight(&player_loc_id)?;
        let npc_descriptions = self.npc_descriptions(&npcs_view); // TODO WIP HERE

        // let players_in = self.get_players_in(&player_loc_id);
        let mut players_view: Vec<EntityState>= Vec::new();
        for p in players_in.clone() {
            let state = self.get_entity_state(&p)?;
            players_view.push(state);
        }
        let room = Room {
            id: loc.id.clone(),
            name: loc.name.clone(),
            description: loc.description.clone(),
            exits: loc.exits.clone(),
            players: players_view,
            items: items_view,
            npcs: npcs_view,
            walls: loc.map.clone(),
            players_in_fight: players_fight,
            npc_descriptions: npc_descriptions,
        };
        Ok((CommandValue::LookValue(room), None))
    }
}

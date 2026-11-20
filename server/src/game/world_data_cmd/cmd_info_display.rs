use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use crate::utils::utiles_assets::fill_walls;
use shared::entity_state::EntityState;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use shared::struct_info_display::InfoDisplay;

impl WorldData {
    pub fn cmd_info_display(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player = self.get_entity(&command.username)?;
        let room_name = player.get_location();
        let room_key = self
            .map_location_name_id
            .get(&room_name)
            .ok_or(ProtocolError::internal("Err location unknown \n"))?;
        let room = self
            .world_config
            .world
            .locations
            .get(room_key)
            .ok_or(ProtocolError::internal("Err location unknown \n"))?;
        let room_display = fill_walls(&room.seed);
        let mut players: Vec<EntityState> = Vec::new();
        let mut pnj: Vec<EntityState> = Vec::new();
        let players_in = self.get_room_players(&room_name);
        let npcs_id = self
            .location_state
            .get(room_key)
            .ok_or(ProtocolError::internal("Err location unknown \n"))?
            .npcs_id
            .clone();
        for name in players_in {
            let p = self.get_entity(&name)?;
            players.push(p.get_state());
        }
        for npc_id in npcs_id {
            let p = self
                .pnj_state
                .get(&npc_id)
                .ok_or(ProtocolError::internal("Error npc not found"))?;
            pnj.push(p.get_state());
        }
        let info_display = InfoDisplay {
            room: room_display,
            players,
            pnj,
        };
        let result = CommandValue::InfoDisplayValue(info_display);
        Ok((result, None))
    }
}

use shared::struct_info_display::InfoDisplay;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use crate::protocol::struct_commands::Command;
use crate::game::struct_world_data::WorldData;
use crate::utils::utiles_assets::fill_walls;

impl WorldData {
    pub fn cmd_info_display(
        &mut self,
        command: &mut Command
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
        let mut coord_players: Vec<(f32, f32)> = Vec::new();
        let mut coord_pnj: Vec<(f32, f32)> = Vec::new();
        let players_in = self.get_room_players(&room_name);
        let mut lst_npcs: Vec<String> = Vec::new();
        for spawn_config in room.spawns.iter() {
            // let npc: String = spawn_config.npc_type.clone();
            for _ in 0..spawn_config.count {
                lst_npcs.push(spawn_config.npc_type.clone());
            }
        }
        for name in players_in {
            let p = self
            .get_entity(&name)?;
            coord_players.push(p.get_coord());
        }
        for name in lst_npcs{
            let p = self
            .get_entity(&name)?;
            coord_pnj.push(p.get_coord());
        }
        let info_display = InfoDisplay{
            room:room_display,
            players_coord: coord_players,
            pnj_coord: coord_pnj
        };
        let result = CommandValue::InfoDisplayValue(info_display);
        Ok((result, None))
    }
}
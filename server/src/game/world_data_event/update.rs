use crate::game::{struct_world_data::WorldData, trait_view::View};
use shared::protocol::{ProtocolError, Room, ServerEvent, UpdateInventory};

impl WorldData {
    pub fn update_room(&self, room_id: &str) -> Result<ServerEvent, ProtocolError> {
        let location = self.world_config
        .world.locations
        .get(room_id)
        .ok_or(ProtocolError::internal("Err location unknown\n"))?;
        let room_name = location.name.clone();
        let lst_player = self.get_room_players(&room_name);
        let mut lst_npcs: Vec<String> = Vec::new();
        for spawn_config in location.spawns.iter() {
            // let npc: String = spawn_config.npc_type.clone();
            for _ in 0..spawn_config.count {
                lst_npcs.push(spawn_config.npc_type.clone());
            }
        }
        let mut items_view = Vec::new();
        for i in location.items.clone() {
            let item = self.items
            .get(&i).ok_or(ProtocolError::internal(&format!("Err item not found by key {}", i)))?;
            items_view.push(item.get_view());
        }
        let room = Room {
            id:room_id.to_string(),
            name: room_name,
            description: location.description.clone(),
            exits: location.exits.clone(),
            players: lst_player,
            items: items_view,
            npcs: lst_npcs,
            seed: location.seed.clone()
        };
        let event = ServerEvent::EventUpdateRoom(room);
        return Ok(event)
    }

    pub fn update_inventory(&self, player_name: &str) -> Result<ServerEvent, ProtocolError>{
        let entity_player = self.players_state.get(player_name).ok_or(ProtocolError::internal("Err player unknown.\n"))?;
        let inventory_view = entity_player.get_inventory().get_view();
        let update_inv = UpdateInventory {
            player_name: entity_player.get_name(),
            inventory_view: inventory_view
        };
        let event = ServerEvent::EventUpdateInventory(update_inv);
        Ok(event)
    }

    
}
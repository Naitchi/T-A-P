use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;

impl WorldData {
    pub fn connect(&mut self, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() != 1 {
            return Err("Error parameter for cmd CONNECT: missing arg\n".to_string());
        }
        if self.players_state.contains_key(&parameters[0]) {
            eprint!("{}", format!("{:?}", self.players_state));
            return Err("Error parameter for cmd CONNECT: name already used.\n".to_string());
        }
        // modif coord from self.world_config
        let spawn_coord: (f32, f32) = (1.0, 4.0);
        let spawn_name: String = self
            .world_config
            .world
            .locations
            .get("start")
            .unwrap()
            .name
            .clone();
        let player_name: String = parameters[0].clone();
        let to_add: Entity = Entity::nouvelle(
            player_name,
            spawn_coord,
            true,
            100,
            spawn_name,
            "start".to_string(),
        );
        self.add_player(to_add);
        return Ok(CommandValue::Success);
    }
}

use shared::struct_fight::Status;
use uuid::Uuid;

use crate::game::{struct_player::Entity, struct_world_data::WorldData};

pub struct Fight_Private {
    // TODO faire une propriete start ?
    _id: Uuid,
    turn_nb: u32,
    turn_order: Vec<String>,
    player_turn: String,
    status: Status,
    red: Vec<String>,
    blue: Vec<String>,
}

impl Fight_Private {
    pub fn new_fight() -> Fight_Private {
        Fight_Private {
            _id: Uuid::new_v4(),
            turn_nb: 0,
            status: Status::RUNNING,
            red: Vec::new(),
            blue: Vec::new(),
        }
    }

    pub fn get_turn_order(
        world: &WorldData,
        red: Vec<String>,
        blue: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let mut entities: Vec<&Entity> =
            blue.iter().map(|name| world.get_player(name)).collect();

        // TODO comparer les states de vitesses

        return entities.iter().map(|entity| entity.get_name()).collect()?;
    }

    pub fn add_in_team(&mut self, player_name: String, team_id: usize) {
        match team_id {
            1 => self.team_one.push(player_name),
            2 => self.team_two.push(player_name),
            _ => {}
        }
    }

    pub fn get_team(&self, team_id: usize) -> Vec<String> {
        match team_id {
            1 => self.team_one.clone(),
            2 => self.team_two.clone(),
            _ => {
                let mut combined: Vec<String> = vec![];
                combined.extend(self.team_one.clone());
                combined.extend(self.team_two.clone());
                combined
            }
        }
    }
}

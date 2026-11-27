use shared::protocol::ProtocolError;

use crate::utils::utiles_assets::fill_walls;

use super::struct_world_config::WorldConfig;
use std::{fs::File, io::BufReader};

pub fn load_world_config() -> Result<WorldConfig, ProtocolError> {
    let file = File::open("server/config/world.yaml");
    match file {
        Ok(f) => {
            let reader = BufReader::new(f);
            let config: Result<WorldConfig, yaml_serde::Error> = yaml_serde::from_reader(reader);
            match config {
                Ok(mut result) => {
                    for (key, loc) in result.world.locations.iter_mut() {
                        loc.key = key.clone();
                        loc.map = fill_walls(&loc.seed)
                    }
                    return Ok(result);
                }
                Err(e) => {
                    let message = format!("Error during load world config: {}", e);
                    return Err(ProtocolError::internal(&message));
                }
            }
        }
        Err(e) => {
            let message = format!("Error during reading file yaml: {}", e);
            return Err(ProtocolError::internal(&message));
        }
    }
}

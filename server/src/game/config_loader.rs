use crate::game::struct_world_config::WorldConfig;
use shared::protocol::ProtocolError;
use std::{fs::File, io::BufReader};

pub fn load_world_config() -> Result<WorldConfig, ProtocolError> {
    let file = File::open("server/config/world.yaml")
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    let reader = BufReader::new(file);

    let config: WorldConfig = yaml_serde::from_reader(reader)
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    println!("{:#?}", config);
    Ok(config)
}

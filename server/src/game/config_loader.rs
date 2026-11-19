use std::{fs::File, io::BufReader};
use super::struct_world_config::WorldConfig;

pub fn load_world_config() -> Result <WorldConfig, Box<dyn std::error::Error>> {
    let file = File::open("server/config/world.yaml")?;
    let reader = BufReader::new(file);


    let config: WorldConfig = yaml_serde::from_reader(reader)?;

    return Ok(config)
}
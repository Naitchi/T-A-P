use std::{fs::File, io::BufReader, path::Path};

use super::world_config::WorldConfig;

pub fn load_world_config(
    path: impl AsRef<Path>,
) -> Result<WorldConfig, Box<dyn std::error::Error>> {
    let file = File::open("../config/world.yaml")?;
    let reader = BufReader::new(file);

    let config = yaml_serde::from_reader(reader)?;

    Ok(config)
}
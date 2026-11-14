use std::{fs::File, io::BufReader};
use crate::game::struct_item::ItemType;
use super::struct_world_config::WorldConfig;

pub fn load_world_config() -> Result <WorldConfig, Box<dyn std::error::Error>> {
    let file = File::open("server/config/world.yaml")?;
    let reader = BufReader::new(file);


    let config: WorldConfig = yaml_serde::from_reader(reader)?;

    return Ok(config)
}

#[test]
fn test_currency_deserialization() {
    let yaml = r#"
Currency:
  id: "test"
  amont: 100
"#;

    let result: ItemType = yaml_serde::from_str(yaml).unwrap();

    println!("{:#?}", result);
}
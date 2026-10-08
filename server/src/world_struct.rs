use serde::Deserialize;
use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read},
};

#[derive(Debug, Deserialize)]
pub struct Game {
    pub world: Locations,
    pub items: HashMap<String, Item>,
    pub npcs: HashMap<String, Npc>,
}

#[derive(Debug, Deserialize)]
pub struct Locations {
    pub locations: HashMap<String, Location>,
}

#[derive(Debug, Deserialize)]
pub struct Npc {
    pub name: String,
    pub description: String,
    pub dialogue: Vec<String>,
    pub stats: Stat,
}

#[derive(Debug, Deserialize)]
pub struct Stat {
    pub hp: u16,
}

#[derive(Debug, Deserialize)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub obtainable: bool,
}

#[derive(Debug, Deserialize)]
pub struct Location {
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,

    #[serde(default)]
    pub spawns: Vec<Spawn>,

    #[serde(default)]
    pub items: Vec<String>,

    pub seed: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Spawn {
    pub npc_type: String,
    pub count: u32,
}

impl Game {
    pub fn game_from_yaml(yaml_path: String) -> Result<Game, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(yaml_path)?;
        let game = yaml_serde::from_str(&content)?;
        Ok(game)
    }
}

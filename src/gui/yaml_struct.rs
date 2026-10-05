use std::collections::HashMap;
use serde::{Deserialize};#[derive(Debug, Deserialize)]

pub struct Game {
	world: Locations,
    items: HashMap<String, Item>,
    npcs: HashMap<String, Npc>
}

#[derive(Debug, Deserialize)]
pub struct Locations {
    locations: HashMap<String, Location>
}

#[derive(Debug, Deserialize)]
pub struct Npc {
    name: String,
    description: String,
    dialogue: Vec<String>,
    stats: Stat
}

#[derive(Debug, Deserialize)]
pub struct Stat {
    hp: u16,
}


#[derive(Debug, Deserialize)]
pub struct Item {
    name: String,
    description: String,
    obtainable: bool
}


#[derive(Debug, Deserialize)]
pub struct Location {
	name: String,
	description: String,
	exits: HashMap<String, String>,

	#[serde(default)]
	spawns: Vec<Spawn>,

	#[serde(default)]
	items: Vec<String>,

	seed: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Spawn {
    npc_type: String,
    count: u32,
}
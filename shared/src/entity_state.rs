use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;

use crate::characters_enum::Characters;
use crate::protocol::InventoryView;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    pub name: String,
    pub id: Uuid,
    pub coord: (f32, f32),
    pub stats: HashMap<String, i32>,
    pub location: String,
    pub inventory: InventoryView,
    pub is_fighting: bool,
    pub character: Characters,
    pub equipement: HashMap<String, Option<Uuid>>,
    pub flip: bool,
}

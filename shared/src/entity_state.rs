use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    pub name: String,
    pub coord: (f32, f32),
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
    pub inventory: Vec<(String, u32, u32)>,
    pub is_fighting: bool,
}
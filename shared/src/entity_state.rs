use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct EntityState {
    pub name: String,
    pub coord: (f32, f32),
    pub flip: bool,
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
}

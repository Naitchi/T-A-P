use crate::entity_state::EntityState;

#[derive(Clone, PartialEq)]
pub enum Status {
    BLUEWIN,
    REDWIN,
    RUNNING,
    FLEE,
    WAITING4START,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Team {
    Red,
    Blue,
}

pub struct Fight {
    _id: u32, // uidd,
    turn_nb: u32,
    player_turn: String,
    red: Vec<EntityState>,
    blue: Vec<EntityState>,
    status: Status,
}

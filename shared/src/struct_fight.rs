use crate::entity_state::EntityState;

pub enum Status {
    WIN,
    LOST,
    RUNNING,
    FLEE,
    WAITING4START,
}

pub struct Fight {
    _id: u32,            // uidd,
    turn_nb: u32,        // nombre de tours,
    player_turn: String, // Tour du joueur,
    red: Vec<EntityState>,
    blue: Vec<EntityState>,
    status: Status,
}

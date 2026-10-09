mod game;
mod network;
mod protocol;

// use shared::protocol;
use std::io::{Result};
use crate::network::server::{run_server};
// use crate::game::world_struct::{Game};
fn main() -> Result<()> {
    if let Err(error) = run_server() {
        eprintln!("Server error: {}", error);
    }
    Ok(())
}
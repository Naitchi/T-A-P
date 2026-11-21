use std::io::{Result};
use server::network::server::{run_server};
// use crate::game::world_struct::{Game};
fn main() -> Result<()> {
    if let Err(error) = run_server() {
        eprintln!("Server error: {:#?}", error);
    }
    Ok(())
}
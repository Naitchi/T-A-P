use server::{network::server::run_server, utils::logger::open_log_file};
use std::io::Result;

fn main() -> Result<()> {
    open_log_file();
    if let Err(error) = run_server() {
        eprintln!("Server error: {:#?}", error);
    }
    Ok(())
}

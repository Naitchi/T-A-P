use serde_json::json;
use server::{
    network::server::run_server,
    utils::logger::{log, open_log_file, Level},
};
use std::io::Result;

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    open_log_file();
    if let Err(error) = run_server() {
        log(
            Level::Error,
            "server_stopped",
            json!({ "error": format!("{:?}", error) }),
        );
    }
    Ok(())
}

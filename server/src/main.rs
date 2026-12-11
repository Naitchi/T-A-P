use serde_json::json;
use server::{
    network::server::run_server,
    utils::logger::{log, open_log_file, Level},
};
use std::io::Result;

fn is_debug() -> bool {
    let value = std::env::var("DEBUG").unwrap_or_default();
    if let Ok(debug) = value.trim().parse::<bool>() {
        return debug;
    }
    log(
        Level::Warn,
        "debug_env_invalid",
        json!({"value": value, "fallback": false}),
    );
    false
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    if is_debug() {
        open_log_file();
    }
    if let Err(error) = run_server() {
        log(
            Level::Error,
            "server_stopped",
            json!({ "error": format!("{:?}", error) }),
        );
    }
    Ok(())
}

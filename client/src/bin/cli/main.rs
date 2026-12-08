mod actions;
mod app;
mod fight;
mod input;
mod libs;
mod server_listener;
mod ui;

use app::App;
use std::io::Result;

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    ratatui::run(|terminal| App::default().run(terminal))
}

use chrono::Local;
use serde::Serialize;
use serde_json::Value;
use std::io::Write;
use std::{
    fs::{File, OpenOptions},
    sync::{Mutex, OnceLock},
};

#[derive(Serialize)]
struct Log {
    ts: String,
    level: String,
    event: String,
    #[serde(flatten)]
    fields: Value,
}

static SERVER_LOG: OnceLock<Mutex<File>> = OnceLock::new();

pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    fn name(&self) -> String {
        match self {
            Level::Info => "INFO".to_string(),
            Level::Warn => "WARN".to_string(),
            Level::Error => "ERROR".to_string(),
        }
    }
}

pub fn open_log_file() {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("server.log")
        .expect("impossible to open server.log");
    let _ = SERVER_LOG.set(Mutex::new(file));
}

pub fn log(level: Level, event: &str, fields: Value) {
    let time = Local::now().format("%d/%m/%Y [%H:%M:%S%.3f]").to_string();

    const RED: &str = "\x1b[31m";
    const YELLOW: &str = "\x1b[33m";
    const BLUE: &str = "\x1b[94m";
    const RESET: &str = "\x1b[0m";

    let mut details = String::new();
    if let Value::Object(map) = &fields {
        for (key, value) in map {
            details.push_str(&format!(
                " {}={}",
                key,
                short(&value.to_string())
            ));
        }
    }

    match level {
        Level::Info => {
            println!("{} {}INFO{} {}{}", time, BLUE, RESET, event, details)
        }
        Level::Warn => {
            eprintln!("{} {}WARN{} {}{}", time, YELLOW, RESET, event, details)
        }
        Level::Error => {
            eprintln!("{} {}ERROR{} {}{}", time, RED, RESET, event, details)
        }
    }

    let log_file_entry = Log {
        ts: time,
        level: level.name(),
        event: event.to_string(),
        fields,
    };
    let file_entry = serde_json::to_string(&log_file_entry);
    if let Ok(file_entry) = file_entry {
        if let Some(mutex) = SERVER_LOG.get() {
            if let Ok(mut file) = mutex.lock() {
                let _ = writeln!(file, "{}", file_entry);
            }
        }
    }
}

const MAX_LINE_LEN: usize = 200;

pub fn short(line: &str) -> String {
    let line = line.trim_end();
    if line.chars().count() <= MAX_LINE_LEN {
        return line.to_string();
    }
    let cut: String = line.chars().take(MAX_LINE_LEN).collect();
    format!("{}...", cut)
}

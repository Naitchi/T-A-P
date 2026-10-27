use crate::libs::timestamp;
use client::net::{send_command_to_serv, ServerListener};
use ratatui::DefaultTerminal;
use std::io::Result;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;

const MAX_LOGS: usize = 150;

#[derive(Debug, Default)]
pub struct App {
    pub connection: Connection,
    pub menu_selected: usize,
    pub logs: Logs,
    pub select: Select,
    pub input: Input,
    pub popup: Popup,
    exit: bool,
}

#[derive(Debug, Default)]
pub struct Connection {
    pub writer: Option<TcpStream>,
    pub event_box: Option<Receiver<String>>,
    pub connected: bool,
}

#[derive(Debug, Default)]
pub struct Logs {
    pub lines: Vec<String>,
    pub scroll: u16,
    pub height: u16,
}

#[derive(Debug, Default)]
pub struct Select {
    pub show: bool,
    pub title: String,
    pub options: Vec<String>,
    pub selected: usize,
    pub callback: Option<fn(&mut App, Vec<String>)>,
}

#[derive(Debug, Default)]
pub struct Input {
    pub show: bool,
    pub title: String,
    pub value: String,
}

#[derive(Debug, Default)]
pub struct Popup {
    pub title: String,
    pub options: Vec<(String, fn(&mut App, Vec<String>))>,
    pub selected: usize,
}

impl Logs {
    pub fn push(&mut self, line: String) {
        self.lines.push(line);
        let len = self.lines.len();
        if len > MAX_LOGS {
            self.lines.drain(..len - MAX_LOGS);
        }
        self.scroll = 0;
    }

    pub fn max_scroll(&self) -> u16 {
        (self.lines.len() as u16).saturating_sub(self.height)
    }
}

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.connection.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        self.log(&line);
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if let Err(e) = &self.handle_all_server_lines() {
                self.log(e);
            }
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn exit(&mut self) {
        if self.select.show || self.input.show {
            self.reset_select_options();
        } else {
            if let Err(e) = send_command_to_serv(&mut self.connection.writer, "QUIT") {
                self.log(&e);
            }
            self.exit = true;
        }
    }

    pub fn log(&mut self, message: &str) {
        self.logs.push(format!("[{}] {}", timestamp(), message));
    }

    pub fn reset_select_options(&mut self) {
        self.select = Select::default();
        self.input = Input::default();
        self.popup = Popup::default();
    }
}

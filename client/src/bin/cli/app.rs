use crate::libs::timestamp;
use crate::ui::wrapped_line_count;
use client::net::{send_command_to_serv, ServerListener};
use ratatui::DefaultTerminal;
use shared::protocol::{InventoryView, QuestView, Room};
use shared::struct_fight::{Fight, Team};
use std::io::Result;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;

const MAX_LOGS: usize = 150;

pub type Callback = fn(&mut App, Vec<String>);

#[derive(Debug, Default)]
pub struct App {
    pub connection: Connection,
    pub menu_selected: usize,
    pub logs: Logs,
    pub select: Select,
    pub input: Input,
    pub popup: Popup,
    pub data: Data,
    pub fight: ShowFight,
    exit: bool,
}

#[derive(Debug, Default)]
pub struct Data {
    pub fight: Option<Fight>,
    pub room: Option<Room>,
    pub inventory: Option<InventoryView>,
    pub quests: Option<Vec<QuestView>>,
}

#[derive(Debug, Default)]
pub struct Connection {
    pub writer: Option<TcpStream>,
    pub event_box: Option<Receiver<String>>,
    pub connected: bool,
    pub username: String,
}

#[derive(Debug, Default)]
pub struct ShowFight {
    pub step: Step,
    pub fight_logs: Logs,
    pub selected_option: Option<usize>,
    pub selected_team: Team,
    pub select: Select,
    pub ready: bool,
    pub action: Option<FightAction>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub enum Step {
    WaitTurn,
    SelectAction,
    SelectAttack,
    SelectItem,
    SelectTarget,
    FightOver,
    #[default]
    WaitingForStart,
}

#[derive(Debug, Clone)]
pub enum FightAction {
    Attack(String),
    Item(String),
}

#[derive(Debug, Default)]
pub struct Logs {
    pub lines: Vec<String>,
    pub scroll: u16,
    pub height: u16,
    pub width: u16,
}

#[derive(Debug, Default)]
pub struct Select {
    pub show: bool,
    pub title: String,
    pub options: Vec<SelectOption>,
    pub selected: usize,
    pub callback: Option<Callback>,
}

#[derive(Debug, Clone)]
pub struct SelectOption {
    pub label: String, 
    pub value: String,
}

impl SelectOption {
    pub fn new(label: &str, value: &str) -> SelectOption {
        SelectOption {
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

pub fn to_options(texts: &[&str]) -> Vec<SelectOption> {
    texts
        .iter()
        .map(|text| SelectOption::new(text, text))
        .collect()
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
    pub description: Option<String>,
    pub options: Vec<(String, Callback)>,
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
        let rows: u16 = self
            .lines
            .iter()
            .map(|line| wrapped_line_count(line, self.width))
            .sum();
        rows.saturating_sub(self.height)
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if let Err(e) = self.handle_all_server_lines() {
                self.reset_on_disconnect(&e);
            }
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn reset_on_disconnect(&mut self, reason: &str) {
        let logs = std::mem::take(&mut self.logs);
        *self = App {
            logs,
            ..App::default()
        };
        self.log(reason);
    }

    pub fn exit(&mut self) {
        if self.select.show || self.input.show {
            self.reset_select_options();
        } else {
            self.confirm_quit();
        }
    }

    fn confirm_quit(&mut self) {
        self.popup = Popup {
            title: "Quit".to_string(),
            description: Some("Do you really want to quit the game?".to_string()),
            options: vec![
                ("Yes".to_string(), App::fn_quit),
                ("No".to_string(), App::fn_cancel),
            ],
            selected: 1,
        };
    }

    pub fn quit(&mut self) {
        if let Err(e) =
            send_command_to_serv(&mut self.connection.writer, "QUIT")
        {
            self.log(&e);
        }
        self.exit = true;
    }

    fn fn_quit(&mut self, _: Vec<String>) {
        self.quit();
    }

    fn fn_cancel(&mut self, _: Vec<String>) {}

    pub fn log(&mut self, message: &str) {
        for line in message.lines() {
            self.logs.push(format!("[{}] {}", timestamp(), line));
        }
    }

    pub fn fight_log(&mut self, message: &str) {
        for line in message.lines() {
            self.fight
                .fight_logs
                .push(format!("[{}] {}", timestamp(), line));
        }
    }

    pub fn reset_select_options(&mut self) {
        self.select = Select::default();
        self.input = Input::default();
        self.popup = Popup::default();
    }
}

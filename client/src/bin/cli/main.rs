use chrono::Local;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    layout::{Constraint, Layout},
    style::Style,
    widgets::{Block, Paragraph, Tabs},
    DefaultTerminal, Frame,
};
use std::io::Result;

#[derive(Debug, Clone)]
enum Actions {
    Look,
    Move,
    Take,
    Drop,
    Talk,
    Attack,
    Status,
    Quest,
    Quests,
    Who,
    Group,
    Quit,
}

impl Actions {
    const ALL: [Actions; 12] = [
        Actions::Look,
        Actions::Move,
        Actions::Take,
        Actions::Drop,
        Actions::Talk,
        Actions::Attack,
        Actions::Status,
        Actions::Quest,
        Actions::Quests,
        Actions::Who,
        Actions::Group,
        Actions::Quit,
    ];

    fn label(&self) -> &'static str {
        match self {
            Actions::Look => "Look",
            Actions::Move => "Move",
            Actions::Take => "Take",
            Actions::Drop => "Drop",
            Actions::Talk => "Talk",
            Actions::Attack => "Attack",
            Actions::Status => "Status",
            Actions::Quest => "Quest",
            Actions::Quests => "Quests",
            Actions::Who => "Who",
            Actions::Group => "Group",
            Actions::Quit => "Quit",
        }
    }
}

#[derive(Debug, Default)]
pub struct App {
    selected_option: usize,
    scroll: u16,
    logs_height: u16,
    logs: Vec<String>,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [logs_area, menu_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).areas(frame.area());

        self.logs_height = logs_area.height.saturating_sub(2);
        let first_line = self.max_scroll() - self.scroll;

        let logs = Paragraph::new(format!(
            "{}",
            self.logs
                .as_slice()
                .iter()
                .map(|s| s.clone())
                .collect::<Vec<_>>()
                .join("\n")
        ))
        .block(Block::bordered().title(" Logs "))
        .scroll((first_line, 0));
        frame.render_widget(logs, logs_area);

        let labels = Actions::ALL
            .iter()
            .enumerate()
            .map(|(index, action)| {
                if index == self.selected_option {
                    format!("▶ {} ", action.label())
                } else {
                    format!("  {} ", action.label())
                }
            })
            .collect::<Vec<_>>();

        let menu = Tabs::new(labels)
            .select(self.selected_option)
            .highlight_style(Style::new().yellow().bold())
            .block(Block::bordered().title(" Actions "));

        frame.render_widget(menu, menu_area);
    }

    fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc => self.exit(),
            KeyCode::Left => self.change_selected_option(-1),
            KeyCode::Right => self.change_selected_option(1),
            KeyCode::Enter => self.select_option(),
            KeyCode::Up => self.scroll_up(),
            KeyCode::Down => self.scroll_down(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn max_scroll(&self) -> u16 {
        (self.logs.len() as u16).saturating_sub(self.logs_height)
    }

    fn scroll_up(&mut self) {
        self.scroll = (self.scroll + 1).min(self.max_scroll());
    }

    fn scroll_down(&mut self) {
        self.scroll = self.scroll.saturating_sub(1);
    }

    fn change_selected_option(&mut self, delta: isize) {
        let max: isize = Actions::ALL.len() as isize - 1;
        self.selected_option = (self.selected_option as isize + delta).clamp(0, max) as usize;
    }

    fn select_option(&mut self) {
        let action: &Actions = &Actions::ALL[self.selected_option];
        match action {
            Actions::Quit => self.exit(),
            Actions::Look => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Move => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Take => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Drop => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Talk => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Attack => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Status => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Quest => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Quests => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Who => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            Actions::Group => self.logs.push(format!(
                "[{}] {}: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                action.label(),
            )),
            _ => self.logs.push(format!(
                "[{}] Option number {} selected: No action defined for this option",
                Local::now().format("%H:%M:%S"),
                self.selected_option,
            )),
        }
    }
}

fn main() -> Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

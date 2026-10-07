use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use std::io::Result;

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// updates the application's state based on user input
    fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            // crossterm also emits key release and repeat events on Windows,
            // so only react to presses
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter(1),
            KeyCode::Right => self.increment_counter(1),
            KeyCode::Down => self.decrement_counter(10),
            KeyCode::Up => self.increment_counter(10),
            KeyCode::Char('r') => self.reset_counter(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn reset_counter(&mut self) {
        self.counter = 0;
    }

    fn increment_counter(&mut self, amount: u8) {
        self.counter = self.counter.saturating_add(amount);
    }

    fn decrement_counter(&mut self, amount: u8) {
        self.counter = self.counter.saturating_sub(amount);
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Decrement 10 ".into(),
            "<Down>".blue().bold(),
            " Increment 10 ".into(),
            "<Up>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Reset ".into(),
            "<R>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            match self.counter {
                0..=99 => self.counter.to_string().green(),
                100..=199 => self.counter.to_string().yellow(),
                200..=u8::MAX => self.counter.to_string().red(),
            },
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn main() -> Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

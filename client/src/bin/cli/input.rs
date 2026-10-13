use crate::actions::Actions;
use crate::app::App;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::io::Result;

impl App {
    pub fn handle_events(&mut self) -> Result<()> {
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
            KeyCode::Left => self.change_selected_option_menu(-1),
            KeyCode::Right => self.change_selected_option_menu(1),
            KeyCode::Enter => self.select_option(), // TODO: handle select option
            KeyCode::Up => self.scroll_up(),
            KeyCode::Down => self.scroll_down(),
            _ => {}
        }
    }

    fn scroll_up(&mut self) {
        if self.show_select {
            self.change_selected_option(-1);
        } else {
            self.scroll = self.scroll.saturating_add(1).min(self.max_scroll());
        }
    }

    fn scroll_down(&mut self) {
        if self.show_select {
            self.change_selected_option(1);
        } else {
            self.scroll = self.scroll.saturating_sub(1);
        }
    }

    fn change_selected_option_menu(&mut self, delta: isize) {
        let max: isize = Actions::ALL.len() as isize - 1;
        self.selected_option_menu =
            (self.selected_option_menu as isize + delta).clamp(0, max) as usize;
    }

    fn change_selected_option(&mut self, delta: isize) {
        let max: isize = self.select_options.len() as isize - 1;
        self.selected_option = (self.selected_option as isize + delta).clamp(0, max) as usize;
    }
}

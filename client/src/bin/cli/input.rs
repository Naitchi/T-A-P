use crate::actions::Actions;
use crate::app::App;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::{io::Result, time::Duration};

impl App {
    pub fn handle_events(&mut self) -> Result<()> {
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key_event)
                    if key_event.kind == KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if !self.popup.options.is_empty() {
            self.handle_popup_key(key_event.code);
            return;
        }
        if self.data.fight.is_some() {
            self.handle_fight_key(key_event.code);
            return;
        }
        match key_event.code {
            KeyCode::Char(c) if self.input.show => self.input.value.push(c),
            KeyCode::Backspace => {
                self.input.value.pop();
            }
            KeyCode::Enter => self.handle_enter(),
            KeyCode::Esc => self.exit(),
            KeyCode::Up => self.scroll_up(),
            KeyCode::Down => self.scroll_down(),
            KeyCode::Left => self.change_selected_option_menu(-1),
            KeyCode::Right => self.change_selected_option_menu(1),
            _ => {}
        }
    }

    fn handle_popup_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Enter => self.submit_popup(),
            KeyCode::Esc => self.reset_select_options(),
            KeyCode::Up => self.change_popup_selected_option(-1),
            KeyCode::Down => self.change_popup_selected_option(1),
            _ => {}
        }
    }

    fn handle_enter(&mut self) {
        if !self.connection.connected {
            if self.menu_selected == 0 {
                self.fn_connect(self.input.value.clone());
            } else {
                self.quit();
            }
        } else if self.input.show {
            self.submit_input();
        } else if self.select.show {
            self.submit_select();
        } else {
            self.select_option();
        }
    }

    fn submit_popup(&mut self) {
        let choice = self
            .select
            .options
            .get(self.select.selected)
            .map(|option| option.value.clone())
            .into_iter()
            .collect();
        let (_, callback) = self.popup.options[self.popup.selected].clone();
        callback(self, choice);
        self.reset_select_options();
    }

    fn submit_input(&mut self) {
        if let Some(callback) = self.select.callback {
            let choice =
                self.select.options[self.select.selected].value.clone();
            callback(self, vec![choice, self.input.value.clone()]);
            self.reset_select_options();
        }
    }

    fn submit_select(&mut self) {
        if let Some(callback) = self.select.callback {
            let choice =
                self.select.options[self.select.selected].value.clone();
            let title = self.select.title.clone();
            callback(self, vec![choice]);
            // le callback a pu ouvrir un nouveau select (menu a deux niveaux)
            let reopened = self.select.show && self.select.title != title;
            if !reopened && !self.input.show && self.popup.options.is_empty()
            {
                self.reset_select_options();
            }
        }
    }

    fn scroll_up(&mut self) {
        if self.select.show {
            self.change_selected_option(-1);
        } else {
            self.logs.scroll = self
                .logs
                .scroll
                .saturating_add(1)
                .min(self.logs.max_scroll());
        }
    }

    fn scroll_down(&mut self) {
        if self.select.show {
            self.change_selected_option(1);
        } else {
            self.logs.scroll = self.logs.scroll.saturating_sub(1);
        }
    }

    fn change_popup_selected_option(&mut self, delta: isize) {
        self.popup.selected =
            move_cursor(self.popup.selected, delta, self.popup.options.len());
    }

    fn change_selected_option_menu(&mut self, delta: isize) {
        self.menu_selected =
            move_cursor(self.menu_selected, delta, Actions::ALL.len());
    }

    fn change_selected_option(&mut self, delta: isize) {
        self.select.selected = move_cursor(
            self.select.selected,
            delta,
            self.select.options.len(),
        );
    }
}

pub fn move_cursor(index: usize, delta: isize, len: usize) -> usize {
    let max = len.saturating_sub(1) as isize;
    (index as isize + delta).clamp(0, max) as usize
}

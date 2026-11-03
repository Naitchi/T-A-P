use crate::actions::Actions;
use crate::app::App;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, Clear, List, ListState, Paragraph, Tabs},
    Frame,
};

impl App {
    pub fn draw(&mut self, frame: &mut Frame) {
        if let Some(fight) = &self.data.fight {
            let [top, bottom] = Layout::vertical([
                Constraint::Fill(1),
                Constraint::Length(10),
            ])
            .areas(frame.area());
            let [left, right] = Layout::horizontal([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ])
            .areas(bottom);
            let [allies, ennemies] = Layout::horizontal([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ])
            .areas(top);

            self.draw_top_team(frame, ennemies, allies);
        } else {
            let [main_area, menu_area] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
                    .areas(frame.area());

            self.logs.height = main_area.height.saturating_sub(2);

            if self.select.show {
                self.draw_select(frame, main_area);
            } else {
                self.draw_logs(frame, main_area);
            }

            if self.input.show {
                self.draw_input(frame, menu_area);
            } else {
                self.draw_menu(frame, menu_area);
            }
        }
        self.draw_popup(frame);
    }

    fn draw_logs(&self, frame: &mut Frame, area: Rect) {
        let first_line =
            self.logs.max_scroll().saturating_sub(self.logs.scroll);
        let logs = Paragraph::new(self.logs.lines.join("\n"))
            .block(Block::bordered().title(" Logs "))
            .scroll((first_line, 0));

        frame.render_widget(logs, area);
    }

    fn draw_select(&self, frame: &mut Frame, area: Rect) {
        render_choice_list(
            frame,
            area,
            &self.select.options,
            self.select.selected,
            format!(" Select {}", self.select.title),
            " <Esc> to cancel, <Up> & <Down> to navigate, <Enter> to select your choice ",
        );
    }

    fn draw_input(&self, frame: &mut Frame, area: Rect) {
        let input = Paragraph::new(self.input.value.as_str())
            .block(Block::bordered().title(self.input.title.as_str()));

        frame.render_widget(input, area);
    }

    fn draw_menu(&self, frame: &mut Frame, area: Rect) {
        let labels: Vec<&str> = if self.connection.connected {
            Actions::ALL.iter().map(Actions::label).collect()
        } else {
            vec!["Connect", "Quit"]
        };
        let labels = labels.iter().enumerate().map(|(index, label)| {
            let cursor = if index == self.menu_selected {
                "▶"
            } else {
                " "
            };
            format!("{cursor} {label} ")
        });

        let menu = Tabs::new(labels)
            .select(self.menu_selected)
            .highlight_style(Style::new().yellow().bold())
            .block(Block::bordered().title(" Actions "));

        frame.render_widget(menu, area);
    }

    fn draw_popup(&self, frame: &mut Frame) {
        if self.popup.options.is_empty() {
            return;
        };
        let options = self
            .popup
            .options
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<String>>();
        let area = frame
            .area()
            .centered(Constraint::Max(75), Constraint::Max(5));

        frame.render_widget(Clear, area);
        render_choice_list(
            frame,
            area,
            &options,
            self.popup.selected,
            format!(" {} ", self.popup.title),
            " <Esc> cancel, <Up> & <Down> navigate, <Enter> select. ",
        );
    }
    /*
      Il me faut 3 areas
      Une grande au dessus avec les ennemies
      deux sur les cotes pour les logs et le select.
    */
    // TODO faire les frames et tout selon les etapes.
    fn draw_top_team(&self, frame: &mut Frame, area1: Rect, area2: Rect) {
        if let Some(fight) = &self.data.fight {
            let ennemies_options = fight
                .blue
                .iter()
                .map(|entity| entity.name.clone())
                .collect::<Vec<String>>();
            let allies_options = fight
                .red
                .iter()
                .map(|entity| entity.name.clone())
                .collect::<Vec<String>>();
            render_fight_choice_list(
                frame,
                area1,
                &ennemies_options,
                self.fight.selected_option,
                " Allies ".to_string(),
                "",
            );
            render_fight_choice_list(
                frame,
                area2,
                &allies_options,
                self.fight.selected_option,
                " Ennemies ".to_string(),
                "",
            );
        }
    }
}

fn render_fight_choice_list(
    frame: &mut Frame,
    area: Rect,
    options: &[String],
    selected: usize,
    title: String,
    help: &str,
) {
    let list = List::new(options.iter().map(String::as_str))
        .highlight_symbol("▶ ")
        .highlight_style(Style::new().blue().bold())
        .block(Block::bordered().title(title).title_bottom(help));
    let mut state = ListState::default().with_selected(None);

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_choice_list(
    frame: &mut Frame,
    area: Rect,
    options: &[String],
    selected: usize,
    title: String,
    help: &str,
) {
    let list = List::new(options.iter().map(String::as_str))
        .highlight_symbol("▶ ")
        .highlight_style(Style::new().blue().bold())
        .block(Block::bordered().title(title).title_bottom(help));
    let mut state = ListState::default().with_selected(Some(selected));

    frame.render_stateful_widget(list, area, &mut state);
}

use crate::actions::Actions;
use crate::app::App;
use ratatui::{
    layout::{Constraint, Layout},
    style::Style,
    widgets::{Block, List, ListState, Paragraph, Tabs},
    Frame,
};

impl App {
    pub fn draw(&mut self, frame: &mut Frame) {
        let [logs_area, menu_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).areas(frame.area());

        self.logs_height = logs_area.height.saturating_sub(2);
        let first_line = self.max_scroll().saturating_sub(self.scroll);

        if !self.show_select {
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
        } else {
            let list = List::new(self.select_options.iter().map(|option| option.as_str()))
                .highlight_symbol("▶ ")
                .highlight_style(Style::new().blue().bold())
                .block(
                    Block::bordered()
                        .title(format!(" Select {}", self.select_title))
                        .title_bottom(" <Esc> to cancel, <Up> & <Down> to navigate, <Enter> to select your choice "),
                );
            let mut state = ListState::default().with_selected(Some(self.selected_option));
            frame.render_stateful_widget(list, logs_area, &mut state);
        }

        if self.show_input {
            let menu = Paragraph::new(self.input.as_str())
                .block(Block::bordered().title(self.title_input.clone()));

            frame.render_widget(menu, menu_area);
        } else if !self.connected {
            let labels = vec!["Connect", "Quit"]
                .iter()
                .enumerate()
                .map(|(index, action)| {
                    if index == self.selected_option_menu {
                        format!("▶ {} ", action)
                    } else {
                        format!("  {} ", action)
                    }
                })
                .collect::<Vec<_>>();

            let menu = Tabs::new(labels)
                .select(self.selected_option_menu)
                .highlight_style(Style::new().yellow().bold())
                .block(Block::bordered().title(" Actions "));

            frame.render_widget(menu, menu_area);
        } else {
            let labels = Actions::ALL
                .iter()
                .enumerate()
                .map(|(index, action)| {
                    if index == self.selected_option_menu {
                        format!("▶ {} ", action.label())
                    } else {
                        format!("  {} ", action.label())
                    }
                })
                .collect::<Vec<_>>();

            let menu = Tabs::new(labels)
                .select(self.selected_option_menu)
                .highlight_style(Style::new().yellow().bold())
                .block(Block::bordered().title(" Actions "));

            frame.render_widget(menu, menu_area);
        }
    }
}

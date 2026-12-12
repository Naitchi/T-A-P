use crate::actions::Actions;
use crate::app::{to_options, App, Logs, SelectOption, Step};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{
        Block, Clear, HighlightSpacing, List, ListState, Padding, Paragraph,
        Tabs, Wrap,
    },
    Frame,
};
use shared::entity_state::EntityState;
use shared::struct_fight::Team;

impl App {
    pub fn draw(&mut self, frame: &mut Frame) {
        if self.data.fight.is_some() {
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

            self.fight.fight_logs.height = right.height.saturating_sub(2);
            self.fight.fight_logs.width = right.width.saturating_sub(2);

            self.draw_fight(frame, allies, ennemies);
            self.draw_fight_menu(frame, left);
            render_logs(
                frame,
                right,
                &self.fight.fight_logs,
                " Fight logs ",
                Style::new(),
            );
        } else {
            let width = frame.area().width.saturating_sub(2);
            let bottom_height =
                wrapped_line_count(&self.input.value, width) + 2;
            let [main_area, menu_area] = Layout::vertical([
                Constraint::Fill(1),
                Constraint::Length(bottom_height),
            ])
            .areas(frame.area());

            self.logs.height = main_area.height.saturating_sub(2);
            self.logs.width = main_area.width.saturating_sub(2);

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
        let dirt = Style::new().fg(DIRT);
        render_logs(frame, area, &self.logs, " Logs ", dirt);
        // grass on top: recolor the top border row
        let top = Rect { height: area.height.min(1), ..area };
        frame.buffer_mut().set_style(top, Style::new().fg(GRASS));
    }

    fn draw_select(&self, frame: &mut Frame, area: Rect) {
        render_choice_list(
            frame,
            area,
            &labels_of(&self.select.options),
            self.select.selected,
            format!(" Select {}", self.select.title),
            " <Esc> to cancel, <Up> & <Down> to navigate, <Enter> to select your choice ",
        );
    }

    fn draw_input(&self, frame: &mut Frame, area: Rect) {
        let input = Paragraph::new(self.input.value.as_str())
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(self.input.title.as_str()));

        frame.render_widget(input, area);
    }

    pub fn menu_labels(&self) -> Vec<&'static str> {
        if self.connection.connected {
            Actions::ALL.iter().map(Actions::label).collect()
        } else {
            vec!["Connect", "Quit"]
        }
    }

    fn draw_menu(&self, frame: &mut Frame, area: Rect) {
        let labels = self.menu_labels();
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
        let title = format!(" {} ", self.popup.title);
        let help = " <Esc> cancel, <Up> & <Down> navigate, <Enter> select. ";
        let Some(description) = &self.popup.description else {
            let area = frame
                .area()
                .centered(Constraint::Max(75), Constraint::Max(5));
            frame.render_widget(Clear, area);
            render_choice_list(
                frame,
                area,
                &options,
                self.popup.selected,
                title,
                help,
            );
            return;
        };
        let width = frame.area().width.min(75);
        let text_lines =
            wrapped_line_count(description, width.saturating_sub(4));
        let height = text_lines + 2 + options.len() as u16 + 2;
        let area = frame
            .area()
            .centered(Constraint::Length(width), Constraint::Max(height));
        frame.render_widget(Clear, area);
        let block = Block::bordered().title(title).title_bottom(help);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let [text_area, _, list_area] = Layout::vertical([
            Constraint::Length(text_lines),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(inner);
        frame.render_widget(
            Paragraph::new(description.as_str())
                .wrap(Wrap { trim: true })
                .block(Block::new().padding(Padding::horizontal(1))),
            text_area,
        );
        let list = List::new(options.iter().map(String::as_str))
            .highlight_symbol("▶ ")
            .highlight_style(Style::new().blue().bold());
        let mut state =
            ListState::default().with_selected(Some(self.popup.selected));
        frame.render_stateful_widget(list, list_area, &mut state);
    }

    fn draw_fight(&self, frame: &mut Frame, allies: Rect, ennemies: Rect) {
        let Some(fight) = &self.data.fight else {
            return;
        };
        let cursor = |team: Team| {
            if self.fight.step == Step::SelectTarget
                && self.fight.selected_team == team
            {
                self.fight.selected_option
            } else {
                None
            }
        };

        render_fight_choice_list(
            frame,
            allies,
            &team_lines(&fight.red),
            cursor(Team::Red),
            " Allies ".to_string(),
            Style::new().blue(),
        );
        render_fight_choice_list(
            frame,
            ennemies,
            &team_lines(&fight.blue),
            cursor(Team::Blue),
            " Ennemies ".to_string(),
            Style::new().red(),
        );
    }

    fn draw_fight_menu(&mut self, frame: &mut Frame, area: Rect) {
        let help = match self.fight.step {
            Step::WaitingForStart
            | Step::SelectAction
            | Step::SelectAttack
            | Step::SelectItem
            | Step::SelectTarget => {
                " <Esc> back, arrows to move, <Enter> select "
            }
            Step::WaitTurn => " <Esc> quit, <Up>/<Down> scroll the logs ",
            Step::FightOver => " <Enter>/<Esc> leave the fight ",
        };
        let text = match self.fight.step {
            Step::WaitingForStart => {
                if self.fight.ready {
                    self.fight.select.options = to_options(&["UNREADY"])
                } else {
                    self.fight.select.options = to_options(&["READY"])
                }
                String::new()
            }
            Step::WaitTurn => {
                let turn = self
                    .data
                    .fight
                    .as_ref()
                    .and_then(|fight| fight.player_turn.clone());
                match turn {
                    Some(name) if name != self.connection.username => {
                        format!("Waiting for {name}'s turn...")
                    }
                    _ => "Waiting for your turn...".to_string(),
                }
            }
            Step::SelectTarget => "Choose your target".to_string(),
            Step::SelectItem if self.fight.select.options.is_empty() => {
                "You have no item to use.".to_string()
            }
            _ => String::new(),
        };

        if text.is_empty() {
            let title = match self.fight.step {
                Step::SelectAttack => {
                    " What attack do you want to use ? ".to_string()
                }
                Step::SelectItem => {
                    " What item do you want to use ? ".to_string()
                }
                Step::FightOver => self.fight_over_title(),
                _ => " Fight ".to_string(),
            };
            render_choice_list(
                frame,
                area,
                &labels_of(&self.fight.select.options),
                self.fight.select.selected,
                title,
                help,
            );
        } else {
            let paragraph = Paragraph::new(text)
                .block(Block::bordered().title(" Fight ").title_bottom(help));

            frame.render_widget(paragraph, area);
        }
    }
}

const GRASS: Color = Color::Rgb(58, 110, 38);
const DIRT: Color = Color::Rgb(121, 85, 58);

fn render_logs(
    frame: &mut Frame,
    area: Rect,
    logs: &Logs,
    title: &str,
    border: Style,
) {
    let first_line = logs.max_scroll().saturating_sub(logs.scroll);
    let block = Block::bordered().title(title).border_style(border);
    let paragraph = Paragraph::new(logs.lines.join("\n"))
        .wrap(Wrap { trim: true })
        .block(block)
        .scroll((first_line, 0));

    frame.render_widget(paragraph, area);
}

fn labels_of(options: &[SelectOption]) -> Vec<String> {
    options.iter().map(|option| option.label.clone()).collect()
}

fn team_lines(team: &[EntityState]) -> Vec<String> {
    team.iter()
        .map(|entity| {
            let hp = entity.stats.get("hp").copied().unwrap_or(0);
            let hp_max = entity.stats.get("hp_max").copied().unwrap_or(0);
            format!("{}: hp: {}/{}", entity.name, hp, hp_max)
        })
        .collect()
}

fn render_fight_choice_list(
    frame: &mut Frame,
    area: Rect,
    options: &[String],
    selected: Option<usize>,
    title: String,
    border: Style,
) {
    let list = List::new(options.iter().map(String::as_str))
        .highlight_symbol("▶ ")
        .highlight_spacing(HighlightSpacing::Always)
        .highlight_style(Style::new().blue().bold())
        .block(Block::bordered().title(title).border_style(border));
    let mut state = ListState::default().with_selected(selected);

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

pub fn wrapped_line_count(text: &str, width: u16) -> u16 {
    let width = width.max(1) as usize;
    let mut lines: u16 = 1;
    let mut current = 0;
    for word in text.split_whitespace() {
        let len = word.chars().count();
        if current == 0 {
            current = len;
        } else if current + 1 + len <= width {
            current += 1 + len;
        } else {
            lines += 1;
            current = len;
        }
        while current > width {
            lines += 1;
            current -= width;
        }
    }
    lines
}

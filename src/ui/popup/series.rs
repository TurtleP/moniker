use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    macros::constraints,
    widgets::{ListItem, ListState},
};

use crate::{
    keys::action::Action,
    matchers::SeriesMatch,
    ui::{
        popup::{Popup, PopupResult},
        style::list,
    },
};

pub struct SeriesPopup {
    list_state: ListState,
    matches: Vec<SeriesMatch>,
}

impl Popup for SeriesPopup {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .matches
            .iter()
            .map(|m| ListItem::new(m.series.to_string()))
            .collect();

        let len = items.len();
        let index = self.list_state.selected().map_or(1, |v| v.min(len - 1) + 1);

        let title = format!("Select a Series {index}/{len}");
        let list = list(&title, items);
        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn constraints(&self) -> [Constraint; 2] {
        constraints![==50%, ==7]
    }

    fn keypressed(&mut self, action: &Action) -> PopupResult {
        match action {
            Action::Confirm => {
                return match self.list_state.selected() {
                    Some(index) => PopupResult::SeriesMatch(self.matches[index].clone()),
                    None => PopupResult::Consume,
                };
            }
            Action::MoveUp => self.list_state.select_previous(),
            Action::MoveDown => self.list_state.select_next(),
            _ => {}
        }
        PopupResult::Consume
    }
}

impl SeriesPopup {
    pub fn new(matches: Vec<SeriesMatch>) -> Self {
        Self {
            matches,
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}

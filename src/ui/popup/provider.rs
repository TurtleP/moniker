use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    macros::constraints,
    widgets::{ListItem, ListState},
};

use crate::{
    keys::action::Action,
    matchers::provider::Provider,
    ui::{
        popup::{Popup, PopupResult},
        style::list,
    },
};

pub struct ProviderPopup {
    list_state: ListState,
}

impl Default for ProviderPopup {
    fn default() -> Self {
        Self {
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}

impl Popup for ProviderPopup {
    fn constraints(&self) -> [Constraint; 2] {
        let height = Provider::ALL.len();
        constraints![==50%, ==height as u16 + 2]
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = Provider::ALL
            .iter()
            .map(|p| ListItem::from(p.name()))
            .collect();

        let list = list("Select a Source", items);
        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn keypressed(&mut self, action: &Action) -> PopupResult {
        match action {
            Action::Cancel | Action::Quit => return PopupResult::Close,
            Action::Confirm => {
                return match self.list_state.selected() {
                    Some(i) => PopupResult::Provider(Provider::ALL[i].clone()),
                    None => PopupResult::Consume,
                };
            }
            Action::MoveDown => self.list_state.select_next(),
            Action::MoveUp => self.list_state.select_previous(),
            _ => {}
        };
        PopupResult::Consume
    }
}

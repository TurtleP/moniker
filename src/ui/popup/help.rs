use ratatui::{
    Frame,
    layout::Rect,
    macros::constraints,
    widgets::{Row, Table},
};

use crate::{
    keys::{action::Action, bindings::KEY_MAP},
    ui::{
        popup::{Popup, PopupResult},
        style::block,
    },
};

#[derive(Default)]
pub struct HelpPopup;

impl Popup for HelpPopup {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let rows = KEY_MAP.iter().map(|b| Row::new(b.as_row()));
        let title = format!("Help: {} or {} to close.", Action::Quit, Action::Cancel);

        let table = Table::new(rows, constraints![==25%, ==75%])
            .column_spacing(1)
            .block(block(title));

        frame.render_widget(table, area);
    }

    fn keypressed(&mut self, action: &Action) -> PopupResult {
        match action {
            Action::Quit | Action::ShowHelp | Action::Cancel => PopupResult::Close,
            _ => PopupResult::Consume,
        }
    }
}

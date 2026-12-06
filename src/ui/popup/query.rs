use ratatui::{
    Frame,
    layout::{Constraint, Position, Rect},
    macros::constraints,
};

use crate::{
    keys::action::Action,
    ui::{
        popup::{Popup, PopupResult},
        style::input,
    },
};

pub struct QueryPopup {
    query: String,
    editing: bool,
}

impl Default for QueryPopup {
    fn default() -> Self {
        Self {
            query: String::new(),
            editing: true,
        }
    }
}

impl Popup for QueryPopup {
    fn constraints(&self) -> [Constraint; 2] {
        constraints![==50%, ==3]
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let input = input("Series Search", &self.query);

        let x = (area.x + 1).saturating_add(self.query.len() as u16);
        let position = Position::new(x, area.y + 1);
        frame.set_cursor_position(position);

        frame.render_widget(input, area);
    }

    fn keypressed(&mut self, action: &Action) -> PopupResult {
        match action {
            Action::Confirm => {
                self.editing = false;
                return PopupResult::Query(self.query.clone());
            }
            Action::Cancel => PopupResult::Close,
            _ => PopupResult::Consume,
        }
    }

    fn accepts_text(&self) -> bool {
        true
    }

    fn text_input(&mut self, char: char) {
        if !self.editing {
            return;
        }
        self.query.push(char);
    }

    fn backspace(&mut self) {
        if !self.editing {
            return;
        }
        self.query.pop();
    }
}

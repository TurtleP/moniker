use std::fmt::Display;

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    macros::constraints,
    widgets::Paragraph,
};

use crate::{
    keys::action::Action,
    ui::{
        popup::{Popup, PopupResult},
        style::block,
    },
};

#[derive(Copy, Clone)]
pub enum InfoPopupType {
    Info,
    Error,
}

pub struct InfoPopup {
    text: String,
    info_type: InfoPopupType,
}

impl Display for InfoPopupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InfoPopupType::Info => write!(f, "Info"),
            InfoPopupType::Error => write!(f, "Error"),
        }
    }
}

impl Popup for InfoPopup {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let body = Paragraph::new(self.text.clone())
            .centered()
            .block(block(self.info_type));
        frame.render_widget(body, area);
    }

    fn keypressed(&mut self, action: &Action) -> PopupResult {
        match action {
            Action::Confirm | Action::Cancel => PopupResult::Close,
            _ => PopupResult::Consume,
        }
    }

    fn constraints(&self) -> [Constraint; 2] {
        let height = self.text.split("\n").count() as u16;
        constraints![==50%, ==height + 2]
    }
}

impl InfoPopup {
    pub fn new(info_type: InfoPopupType, text: &str) -> Self {
        Self {
            text: text.to_string(),
            info_type,
        }
    }
}

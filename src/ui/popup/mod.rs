use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    macros::constraints,
};

use crate::{
    keys::action::Action,
    matchers::{SeriesMatch, provider::Provider},
    ui::popup::info::InfoPopupType,
};

pub mod help;
pub mod info;
pub mod manager;
pub mod provider;
pub mod query;
pub mod series;

#[derive(Clone)]
pub enum PopupKind {
    Help,
    Provider,
    Query,
    Info(InfoPopupType, String),
    SeriesMatch(Vec<SeriesMatch>),
}

impl PopupKind {
    pub fn info(msg: impl ToString) -> Self {
        PopupKind::Info(InfoPopupType::Info, msg.to_string())
    }

    pub fn error(msg: impl ToString) -> Self {
        PopupKind::Info(InfoPopupType::Error, msg.to_string())
    }
}

pub enum PopupResult {
    None,
    Close,
    Consume,
    Provider(Provider),
    SeriesMatch(SeriesMatch),
    Query(String),
}

impl PopupResult {
    fn keeps_open(&self) -> bool {
        matches!(self, Self::Consume)
    }
}

const CENTERED: [Constraint; 2] = constraints![==50%, ==50%];

pub trait Popup {
    fn render(&mut self, frame: &mut Frame, area: Rect);
    fn keypressed(&mut self, action: &Action) -> PopupResult;
    fn accepts_text(&self) -> bool {
        false
    }
    fn text_input(&mut self, _c: char) {}
    fn backspace(&mut self) {}
    fn constraints(&self) -> [Constraint; 2] {
        CENTERED
    }
}

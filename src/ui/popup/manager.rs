use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, widgets::Clear};

use crate::{
    keys::bindings,
    ui::popup::{
        Popup, PopupKind, PopupResult, help::HelpPopup, info::InfoPopup, provider::ProviderPopup,
        query::QueryPopup, series::SeriesPopup,
    },
};

#[derive(Default)]
pub struct PopupManager {
    active: Option<Box<dyn Popup>>,
}

impl PopupManager {
    pub fn open(&mut self, kind: PopupKind) {
        let active: Box<dyn Popup> = match kind {
            PopupKind::Help => Box::new(HelpPopup),
            PopupKind::Provider => Box::new(ProviderPopup::default()),
            PopupKind::Query => Box::new(QueryPopup::default()),
            PopupKind::SeriesMatch(matches) => Box::new(SeriesPopup::new(matches)),
            PopupKind::Info(info_type, text) => Box::new(InfoPopup::new(info_type, &text)),
        };
        self.active = Some(active);
    }

    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub fn close(&mut self) {
        self.active = None;
    }

    pub fn render(&mut self, frame: &mut Frame) {
        if let Some(dialog) = &mut self.active {
            let [horizontal, vertical] = dialog.constraints();
            let area = frame.area().centered(horizontal, vertical);

            frame.render_widget(Clear, area);
            dialog.render(frame, area);
        }
    }

    pub fn keypressed(&mut self, key: &KeyEvent) -> PopupResult {
        let Some(dialog) = &mut self.active else {
            return PopupResult::None;
        };
        let result = match key.code {
            KeyCode::Char(char) if dialog.accepts_text() => {
                dialog.text_input(char);
                return PopupResult::None;
            }
            KeyCode::Backspace if dialog.accepts_text() => {
                dialog.backspace();
                return PopupResult::None;
            }
            code => match bindings::action_for(code) {
                Some(action) => dialog.keypressed(&action),
                None => return PopupResult::None,
            },
        };
        if !result.keeps_open() {
            self.close();
        }
        result
    }
}

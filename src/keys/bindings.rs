use crossterm::event::KeyCode;
use itertools::Itertools;
use strum::EnumCount;

use crate::keys::action::Action;

pub struct Binding {
    pub keys: &'static [KeyCode],
    pub action: Action,
}

impl Binding {
    pub const fn new(keys: &'static [KeyCode], action: Action) -> Self {
        Self { keys, action }
    }

    pub fn matches(&self, key: KeyCode) -> bool {
        self.keys.contains(&key)
    }

    pub fn as_row(&self) -> [String; 2] {
        [
            self.keys.iter().map(|s| format!("<{s}>")).join(", "),
            self.action.to_string(),
        ]
    }
}

pub const KEY_MAP: &[Binding; Action::COUNT] = &[
    Binding::new(&[KeyCode::Char('q')], Action::Quit),
    Binding::new(&[KeyCode::Up], Action::MoveUp),
    Binding::new(&[KeyCode::Down], Action::MoveDown),
    Binding::new(&[KeyCode::Enter], Action::Confirm),
    Binding::new(&[KeyCode::Esc], Action::Cancel),
    Binding::new(&[KeyCode::Char('?')], Action::ShowHelp),
    Binding::new(&[KeyCode::Char('/')], Action::QuerySearch),
    Binding::new(&[KeyCode::Char('s')], Action::ChangeSource),
    Binding::new(&[KeyCode::Char('r')], Action::RenameFile),
    Binding::new(&[KeyCode::Char('a')], Action::RenameAllFiles),
];

pub fn action_for(key: KeyCode) -> Option<Action> {
    KEY_MAP.iter().find(|b| b.matches(key)).map(|b| b.action)
}

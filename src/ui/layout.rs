use ratatui::{
    layout::{Constraint, Layout, Rect},
    macros::constraints,
};

pub struct AppLayout {
    pub files_list: Rect,
    pub rename_list: Rect,
}

const H_SPLIT: [Constraint; 2] = constraints![*=1, *=1];

impl AppLayout {
    pub fn new(area: Rect) -> Self {
        let [files_list, rename_list] = Layout::horizontal(H_SPLIT).areas(area);

        Self {
            files_list,
            rename_list,
        }
    }
}

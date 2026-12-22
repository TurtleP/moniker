use ratatui::{
    layout::HorizontalAlignment,
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, List, ListItem, Paragraph},
};

pub struct Theme;

impl Theme {
    pub const ACCENT: Color = Color::LightCyan;

    pub fn new() -> Style {
        Style::default()
    }

    pub fn selected() -> Style {
        Style::default().add_modifier(Modifier::REVERSED)
    }

    pub fn title() -> Style {
        Style::default()
            .fg(Theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    }

    pub fn matched() -> Style {
        Style::default().fg(Color::Green)
    }
}

pub fn block<'text>(title: impl ToString) -> Block<'text> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title.to_string())
        .title_alignment(HorizontalAlignment::Center)
        .title_style(Theme::title())
}

pub fn list<'item>(title: &'item str, items: Vec<ListItem<'item>>) -> List<'item> {
    List::new(items)
        .block(block(title))
        .highlight_style(Theme::selected())
}

pub fn input<'text>(title: &'text str, body: &'text str) -> Paragraph<'text> {
    Paragraph::new(body).block(block(title))
}

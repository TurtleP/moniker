use ratatui::{Frame, widgets::ListItem};

use crate::{
    files::workspace::Workspace,
    matchers::provider::Provider,
    ui::{layout::AppLayout, style},
};

fn entry_to_list<T: ToString>(items: &[T]) -> Vec<ListItem<'static>> {
    items.iter().map(|i| ListItem::new(i.to_string())).collect()
}

pub fn render(
    frame: &mut Frame,
    layout: &AppLayout,
    workspace: &mut Workspace,
    provider: &Provider,
) {
    let state = &mut workspace.state.clone();
    let local_list = style::list("Files", entry_to_list(&workspace.files()));
    frame.render_stateful_widget(local_list, layout.files_list, state);

    let provider_name = provider.name();
    let title = format!("Rename • {provider_name}");

    let items: Vec<ListItem> = workspace
        .names()
        .into_iter()
        .map(|name| {
            let style = if workspace.is_matched(&name) {
                style::Theme::matched()
            } else {
                style::Theme::new()
            };
            ListItem::new(name.to_string()).style(style)
        })
        .collect();

    let remote_list = style::list(&title, items);
    frame.render_widget(remote_list, layout.rename_list);
}

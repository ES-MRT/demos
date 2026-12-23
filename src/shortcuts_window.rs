use bk::prelude::*;
use bk::views::feedback::ContentUnavailableView;

use crate::commands::use_commands;
use crate::grouped::{Scrolled, grouped_form, title_bar};
use crate::pages::split_views::under_bar;

type Group = (&'static str, &'static [(&'static str, &'static str)]);

const GROUPS: [Group; 2] = [
    (
        "General",
        &[
            ("Move to the Menu Bar", "⌃F2"),
            ("Find Pages", "⌘F"),
            ("Settings", "⌘,"),
            ("Keyboard Shortcuts", "⌘/"),
            ("Show or Hide the Sidebar", "⌃⌘S"),
            ("Toggle Compact Width", "⇧⌘M"),
            ("Close Current Window", "⌘W"),
            ("Quit", "⌘Q"),
        ],
    ),
    (
        "Tab View",
        &[
            ("New Tab", "⌘T"),
            ("New Window", "⌘N"),
            ("Close Tab", "⌘W"),
            ("Show All Tabs", "⇧⌘\\"),
            ("Previous Tab", "⌃⇧⇥"),
            ("Next Tab", "⌃⇥"),
            ("First Tab", "⌃↖"),
            ("Last Tab", "⌃↘"),
            ("Move Tab Left", "⌃⇧⇞"),
            ("Move Tab Right", "⌃⇧⇟"),
            ("Move Tab to Start", "⌃⇧↖"),
            ("Move Tab to End", "⌃⇧↘"),
            ("Switch to Tab 1–9", "⌘1 … ⌘9"),
            ("Switch to Tab 10", "⌘0"),
        ],
    ),
];

/// The app's own window of keyboard shortcuts.
pub fn shortcuts_window() -> Element {
    use_commands();
    let search = use_state(String::new);
    let query = search.read().to_lowercase();
    let groups: Vec<_> = GROUPS
        .into_iter()
        .map(|(title, shortcuts)| {
            let found = shortcuts
                .iter()
                .filter(|(title, _)| title.to_lowercase().contains(&query));
            (title, found.collect::<Vec<_>>())
        })
        .filter(|(_, shortcuts)| !shortcuts.is_empty())
        .collect();
    let content = if groups.is_empty() {
        rect()
            .expanded()
            .center()
            .child(ContentUnavailableView::search(&search.read()))
            .into_element()
    } else {
        let form = groups
            .into_iter()
            .fold(grouped_form(true), |form, (title, shortcuts)| {
                form.section(
                    shortcuts
                        .into_iter()
                        .fold(Section::titled(title), |section, (title, keys)| {
                            section.row(Row::value(*title, *keys))
                        }),
                )
            });
        Scrolled::from(form).into_element()
    };
    under_bar(
        title_bar("Keyboard Shortcuts").toolbar(ToolbarItem::new(
            ToolbarItemPlacement::PrimaryAction,
            ToolbarSearch::new(search, "Find shortcuts")
                .style(|_| ToolbarSearchStyle { width: 278.0 }),
        )),
        content,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{label, open};

    #[test]
    fn both_groups_are_listed() {
        let window = open(shortcuts_window, 540.0);
        assert!(label(&window, "Move to the Menu Bar").is_some());
        assert!(label(&window, "Show All Tabs").is_some());
    }
}

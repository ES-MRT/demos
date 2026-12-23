//! The app's settings window: pages that show how settings are laid out, and a search over all their rows.

use std::time::Duration;

use bk::app::Shortcut;
use bk::app::ShortcutKey;
use bk::platform::Timers;
use bk::prelude::*;
use bk::views::feedback::ContentUnavailableView;
use bk::views::navigation_stack::{NavigationPath, NavigationStack};
use torin::prelude::{Gaps, Position};

use super::split_views::window_page;
use crate::commands::use_commands;
use crate::controls::card;
use crate::grouped::{Scrolled, described, grouped_form, title_bar};
use crate::layout::{is_window_active, run_demo_button};
use crate::toasts::{Toasts, use_toasts};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Layout,
    Search,
}

impl Tab {
    fn title(self) -> &'static str {
        match self {
            Self::Layout => "Layout",
            Self::Search => "Search",
        }
    }
}

/// The text of a settings row, shared by the pages and the search.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SettingsRow {
    tab: Tab,
    group: &'static str,
    title: &'static str,
    subtitle: &'static str,
}

const fn row(tab: Tab, group: &'static str, title: &'static str) -> SettingsRow {
    SettingsRow {
        tab,
        group,
        title,
        subtitle: "",
    }
}

const SHORTCUT_ROW: &str = "Press the keyboard shortcut";
const ROWS: [SettingsRow; 13] = [
    SettingsRow {
        subtitle: "The tab you see first",
        ..row(Tab::Layout, "Pages", "Layout")
    },
    SettingsRow {
        subtitle: "The tab about finding settings",
        ..row(Tab::Layout, "Pages", "Search")
    },
    row(Tab::Layout, "Groups", "A Group Without a Title"),
    row(Tab::Layout, "Groups", "Pages"),
    row(Tab::Layout, "Groups", "Groups"),
    row(Tab::Layout, "Groups", "Preferences"),
    row(
        Tab::Layout,
        "Preferences",
        "Settings go in rows like this one",
    ),
    row(Tab::Layout, "Toasts", "Show a Toast"),
    row(Tab::Layout, "Subpages", "Open Subpage"),
    row(Tab::Layout, "Subpages", "Open Another Subpage"),
    row(Tab::Search, "Searching", "Click the search field"),
    row(Tab::Search, "Searching", SHORTCUT_ROW),
    row(Tab::Search, "Searching", "Just start typing"),
];

fn matching(search: &str) -> Vec<SettingsRow> {
    let search = search.trim().to_lowercase();
    let is_found = |text: &str| text.to_lowercase().contains(&search);
    ROWS.into_iter()
        .filter(|row| is_found(row.title) || is_found(row.subtitle))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Subpage {
    First,
    Second,
}

impl Subpage {
    fn title(self) -> &'static str {
        match self {
            Self::First => "Subpage",
            Self::Second => "Another Subpage",
        }
    }
}

type Path = State<NavigationPath<Subpage>>;

/// The kit moves the lights of a settings window when a scroll view starts right under its bar.
const GAP: f32 = 2.0;
const BAR: f32 = 88.0;

pub fn settings_window() -> Element {
    use_commands();
    SettingsView.into_element()
}

#[derive(PartialEq)]
struct SettingsView;

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        let mut tab = use_state(|| Tab::Layout);
        let mut path = use_state(NavigationPath::<Subpage>::new);
        let mut search = use_state(String::new);
        // The search result to scroll to and mark for a moment.
        let mut target = use_state(|| None::<SettingsRow>);
        let focus = use_focus_state::<()>();
        // With the focus in the field, typing searches right away.
        use_side_effect_with_deps(&*tab.read(), move |_| focus.set(Some(())));
        use_side_effect(move || {
            let marked = *target.read();
            if marked.is_some() {
                Timers::get().after(Duration::from_millis(1500), move || {
                    let mut target = target;
                    if *target.peek() == marked {
                        target.set(None);
                    }
                });
            }
        });

        let current = *tab.read();
        let subpage = path.read().clone().pop().filter(|_| current == Tab::Layout);
        let query = search.read().clone();
        let page = if query.trim().is_empty() {
            match current {
                Tab::Layout => LayoutSettings { path, target }.into_element(),
                Tab::Search => SearchSettings(target).into_element(),
            }
        } else {
            results(&query, move |row| {
                search.set(String::new());
                *path.write() = NavigationPath::new();
                tab.set(row.tab);
                target.set(Some(row));
            })
        };
        let content = match current {
            Tab::Layout => NavigationStack::new(path, window_page(page), move |page: &Subpage| {
                subpage_view(*page, path)
            })
            .into_element(),
            Tab::Search => window_page(page),
        };
        let tabs = [Tab::Layout, Tab::Search].map(|item| {
            TabButton {
                tab: item,
                is_selected: current == item,
                on_press: Callback::new(move |()| tab.set(item)),
            }
            .into_element()
        });
        let is_active = is_window_active();
        let strip = rect()
            .direction(Direction::Horizontal)
            .child(
                rect()
                    .direction(Direction::Horizontal)
                    .a11y_role(AccessibilityRole::TabList)
                    .a11y_alt("Settings")
                    .children(tabs),
            )
            .maybe_child(subpage.is_none().then(move || {
                rect()
                    .width(Size::px(384.0))
                    .padding(Gaps::new(4.0, 0.0, 0.0, 54.0))
                    .cross_align(Alignment::Center)
                    .child(
                        SearchField::new(search, "Search Settings")
                            .width(Size::px(330.0))
                            .style(move |style| SearchFieldStyle {
                                background: StateValue::new(ShapeStyle::Clear),
                                border: StateValue::new(ShapeStyle::Clear).focused(if is_active {
                                    ShapeStyle::Accent
                                } else {
                                    ShapeStyle::Clear
                                }),
                                ..style
                            })
                            .focused(focus, ()),
                    )
                    .child(ItemLabel {
                        title: "Search",
                        is_selected: false,
                    })
            }));
        let bar = title_bar(subpage.map_or(current.title(), Subpage::title))
            .toolbar_style(WindowToolbarStyle::Preference)
            .toolbar(ToolbarItem::new(ToolbarItemPlacement::Principal, strip));
        rect()
            .width(Size::px(560.0))
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                let find = Shortcut::ctrl(ShortcutKey::Char('f'));
                if find.matches(event.modifiers, &event.key) {
                    *path.write() = NavigationPath::new();
                    focus.set(Some(()));
                }
            })
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(BAR))
                    .layer(Layer::Overlay)
                    .child(bar),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(728.0 - BAR))
                    .child(Toasts(content)),
            )
    }
}

/// The text under an item of the toolbar.
#[derive(PartialEq)]
struct ItemLabel {
    title: &'static str,
    is_selected: bool,
}

impl Component for ItemLabel {
    fn render(&self) -> impl IntoElement {
        let role = match (self.is_selected, is_window_active()) {
            (true, _) => Role::Label,
            (false, true) => Role::SecondaryLabel,
            (false, false) => Role::TertiaryLabel,
        };
        Text::new(self.title)
            .font(CAPTION)
            .foreground_style(ShapeStyle::Role(role))
    }
}

/// A tab in the toolbar of a settings window. The kit's `TabView` draws the same ones, but takes no search beside them.
#[derive(PartialEq)]
struct TabButton {
    tab: Tab,
    is_selected: bool,
    on_press: Callback<(), ()>,
}

impl Component for TabButton {
    fn render(&self) -> impl IntoElement {
        let interaction = bk::interaction::use_interaction();
        let is_selected = self.is_selected;
        let on_press = self.on_press.clone();
        let palette = Palette::current();
        let symbol = match self.tab {
            Tab::Layout => "rectangle.3.group",
            Tab::Search => "magnifyingglass",
        };
        let ink = Rgba {
            a: palette.label.a
                * match (is_window_active(), is_selected) {
                    (true, true) => 1.0,
                    (true, false) => 0.7,
                    (false, _) => 0.6,
                },
            ..palette.label
        };
        let content = rect()
            .width(Size::px(56.0))
            .height(Size::px(50.0))
            .cross_align(Alignment::Center)
            .child(
                rect().height(Size::px(30.0)).center().child(
                    Image::system(Symbol::Named(symbol))
                        .font_size(17.0)
                        .image_scale(ImageScale::Large)
                        .color(ink),
                ),
            )
            .child(ItemLabel {
                title: self.tab.title(),
                is_selected,
            });
        let shape = Shape::RoundedRectangle {
            radius: 8.0,
            style: CornerStyle::Continuous,
        };
        let content = if is_selected {
            content.glass_effect(Glass::REGULAR, shape).into_element()
        } else {
            content.into_element()
        };
        interaction.focus_ring(
            interaction
                .attach(rect(), true)
                .a11y_role(AccessibilityRole::Tab)
                .a11y_alt(self.tab.title())
                .a11y_builder(move |node| node.set_selected(is_selected))
                .on_press(move |_| on_press.call(()))
                .child(content),
            8.0,
        )
    }
}

fn results(search: &str, open: impl FnMut(SettingsRow) + 'static) -> Element {
    let rows = matching(search);
    if rows.is_empty() {
        return rect()
            .expanded()
            .center()
            .child(ContentUnavailableView::search(search))
            .into_element();
    }
    let open = Callback::new(open);
    let section = rows.into_iter().fold(Section::new(), |section, row| {
        let open = open.clone();
        section.row(
            Row::navigation(row.title, move |_| open.call(row)).detail(format!(
                "{} → {}",
                row.tab.title(),
                row.group
            )),
        )
    });
    Scrolled {
        gap: GAP,
        ..grouped_form(false).section(section).into()
    }
    .into_element()
}

/// The rows of `group`, each with an accessory and a place to scroll to.
fn rows(group: &'static str, accessory: impl Fn(&SettingsRow) -> Option<Element>) -> Vec<Row> {
    ROWS.iter()
        .filter(|row| row.group == group)
        .map(|row| {
            let accessory = accessory(row);
            let place = rect().maybe_child(accessory).id(row.title);
            let shown = Row::new(row.title).control(rect().child(place));
            match row.subtitle {
                "" => shown,
                subtitle => shown.detail(subtitle),
            }
        })
        .collect()
}

/// A form that scrolls to the search result and marks it.
#[derive(PartialEq)]
struct SettingsForm {
    form: Form,
    target: State<Option<SettingsRow>>,
}

impl Component for SettingsForm {
    fn render(&self) -> impl IntoElement {
        let scroller = use_scroll_controller();
        let target = self.target;
        let has_reduced_motion = *bk::animation::use_reduced_motion().read();
        let mut reached = use_state(|| None::<SettingsRow>);
        use_side_effect(move || {
            let row = *target.read();
            // After the first layout, which gives the rows their places.
            if *reached.peek() == row || scroller.geometry().content_size.1 == 0.0 {
                return;
            }
            reached.set(row);
            let position = match row {
                None => return,
                // The rows of the last group are links, which have no place of their own: they end the form.
                Some(row) if row.group == "Subpages" => ScrollPosition::edge(Edge::Bottom),
                Some(row) => ScrollPosition::id(row.title, Some(Alignment::Center)),
            };
            let animation = match has_reduced_motion {
                true => Animation::None,
                false => Animation::Spring {
                    duration_ms: 550,
                    bounce: 0.0,
                },
            };
            scroller.scroll_to(position, animation);
        });
        let target = *target.read();
        let accent = Palette::system().accent;
        Scrolled {
            form: self
                .form
                .clone()
                .style(move |style| FormStyle {
                    highlight: StateValue::new(ShapeStyle::Color(Rgba { a: 0.3, ..accent })),
                    ..style
                })
                .highlighted(target.map(|row| row.title.into())),
            scroller: Some(scroller),
            gap: GAP,
        }
    }
}

#[derive(PartialEq)]
struct LayoutSettings {
    path: Path,
    target: State<Option<SettingsRow>>,
}

impl Component for LayoutSettings {
    fn render(&self) -> impl IntoElement {
        let mut path = self.path;
        let toasts = use_toasts();
        let section =
            |section: Section, group, accessory: &dyn Fn(&SettingsRow) -> Option<Element>| {
                rows(group, accessory)
                    .into_iter()
                    .fold(section, Section::row)
            };
        let none = |_: &SettingsRow| None;
        let show = |_: &SettingsRow| {
            Some(
                Button::new("Show")
                    .on_press(move |_| toasts.show("This is a toast"))
                    .into_element(),
            )
        };
        let link = move |title: &'static str, page| {
            Row::navigation(title, move |_| path.write().push(page))
        };
        let form = grouped_form(false)
            .section(
                Section::new().illustration(card([Text::new(
                    "A page can start with a description of what its settings are for.",
                )
                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                .into_element()])),
            )
            .section(section(
                Section::new().header(described(
                    "Pages",
                    "Settings are split into pages. Each page is a tab of this window.",
                )),
                "Pages",
                &none,
            ))
            .section(section(
                Section::new().header(described(
                    "Groups",
                    "Rows that belong together form a group. A group can have a title and a description, and a \
                    description that is too long for one line continues on the next one, as this one does.",
                )),
                "Groups",
                &none,
            ))
            .section(
                section(Section::titled("Preferences"), "Preferences", &none)
                    .footer("Anything else can go below the rows."),
            )
            .section(section(Section::titled("Toasts"), "Toasts", &show))
            .section(
                Section::new()
                    .header(described(
                        "Subpages",
                        "A page can open more pages on top of itself.",
                    ))
                    .row(link("Open Subpage", Subpage::First))
                    .row(link("Open Another Subpage", Subpage::Second)),
            );
        let accent = Palette::system().accent;
        // SwiftUI's `tint.quaternary`, measured.
        let tint = Rgba {
            g: accent.g * 0.78,
            a: 0.145,
            ..accent
        };
        rect()
            .expanded()
            .child(
                HStack::new()
                    .width(Size::fill())
                    .height(Size::px(32.0))
                    .main_align(Alignment::Center)
                    .cross_align(Alignment::Center)
                    .spacing(8.0)
                    .background(color(tint))
                    .child(Image::system(Symbol::Named("info.circle")))
                    .child(Text::new("A page can have a banner")),
            )
            .child(rect().expanded().child(SettingsForm {
                form,
                target: self.target,
            }))
    }
}

#[derive(PartialEq)]
struct SearchSettings(State<Option<SettingsRow>>);

impl Component for SearchSettings {
    fn render(&self) -> impl IntoElement {
        let accessory = |row: &SettingsRow| {
            (row.title == SHORTCUT_ROW).then(|| {
                Text::new("⌘F")
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                    .a11y_alt("Command F")
                    .into_element()
            })
        };
        let section = Section::new().header(described(
            "Searching",
            "The search looks through the rows of every page. There are three ways to start it.",
        ));
        SettingsForm {
            form: grouped_form(true).section(
                rows("Searching", accessory)
                    .into_iter()
                    .fold(section, Section::row),
            ),
            target: self.0,
        }
    }
}

fn subpage_view(page: Subpage, mut path: Path) -> Element {
    window_page(
        rect()
            .expanded()
            .center()
            .spacing(20.0)
            .child(
                Text::new(page.title())
                    .font(LARGE_TITLE)
                    .bold(true)
                    .a11y_role(AccessibilityRole::Heading),
            )
            .maybe_child((page == Subpage::First).then(|| {
                run_demo_button("Open Another Subpage", move |_| {
                    // A second click while the page slides in opens nothing.
                    if path.peek().len() == 1 {
                        path.write().push(Subpage::Second);
                    }
                })
            }))
            .child(
                rect()
                    .position(Position::new_absolute().top(16.0).left(16.0))
                    .child(
                        Button::new("Back")
                            .label(|| {
                                HStack::new()
                                    .spacing(8.0)
                                    .cross_align(Alignment::Center)
                                    .child(
                                        Image::system(Symbol::Named("chevron.backward"))
                                            .cap_centered(),
                                    )
                                    .child(Text::new("Back"))
                            })
                            .keyboard_shortcut(Shortcut::ctrl(ShortcutKey::Char('[')))
                            .on_press(move |_| {
                                path.write().pop();
                            }),
                    ),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, label, open};

    #[test]
    fn the_search_looks_in_titles_and_subtitles() {
        let titles = |search| {
            let found = matching(search);
            found.iter().map(|row| row.title).collect::<Vec<_>>()
        };
        assert_eq!(titles(" TAB "), ["Layout", "Search"]);
        assert_eq!(titles("toast"), ["Show a Toast"]);
        assert!(titles("zzz").is_empty());
    }

    #[test]
    fn tabs_change_the_page() {
        let mut window = open(|| SettingsView.into_element(), 560.0);
        assert!(label(&window, "A page can have a banner").is_some());
        click(&mut window, "Search");
        assert!(label(&window, "Just start typing").is_some());
    }
}

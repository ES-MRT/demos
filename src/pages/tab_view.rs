use std::borrow::Cow;
use std::cell::Cell;
use std::hash::{BuildHasher, RandomState};
use std::sync::LazyLock;

use bk::app::{NEW_TAB, NEW_WINDOW, use_menu_action};
use bk::buttons::MenuButton;
use bk::main_menu::{Menu, use_menu_enabled, use_menu_update};
use bk::menu::{CheckState, MenuItem};
use bk::platform::WindowControls;
use bk::prelude::*;
use bk::theme::color;
use bk::views::table::Visibility;

use super::split_views::under_bar;
use super::style_classes::system;
use super::tab_windows::{self as windows, HAS_ORDER, TABBING};
use crate::layout::{StatusPage, is_window_active, run_demo_button};
use crate::page::Page;

/// Opens a window with tabs.
#[derive(PartialEq)]
pub struct TabViewPage;

impl Component for TabViewPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(
            Page::TabView,
            "WindowOptions::tabbing_identifier, NSWindowTab, NSWindowTabGroup",
        )
        .note(
            "Every tab is a window, so dragging, detaching and the tab overview come from macOS. The \
            kit opens the tabs, and the page gives them their looks, places and pins through AppKit. \
            The native tab bar has no pinned tabs and its context menu is closed to apps. Pinning is \
            built here, and the actions are in the Tab menu, the toolbar and the page's context menu. \
            The kit's pages take dropped files but no dropped text.",
        )
        .child(run_demo_button("Run the Demo", move |_| open.open(WINDOW)))
    }
}

const WINDOW: &str = "tab-view";

/// Asks for one more tab; the kit shows a value it knows again, so each number is used once.
#[derive(Clone, PartialEq)]
struct OneMore(u32);

fn options(window: WindowOptions) -> WindowOptions {
    window
        .size((800, 600))
        .min_size(Some((400, 300)))
        .window_style(WindowStyle::HiddenTitleBar)
        .tabbing_identifier(TABBING)
}

/// The window that New Tab, New Window and the tab bar's + open, so it has to be the app's first group without a value.
pub fn scene() -> WindowGroup {
    WindowGroup::new(WINDOW, "Tab", || TabDemo).options(options)
}

/// The same window as a further tab of the one that asks for it.
pub fn tab_scene() -> WindowGroup {
    WindowGroup::for_value("tab-view-tab", "Tab", |_: OneMore| TabDemo).options(options)
}

/// One tab of the demo.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub title: String,
    pub symbol: Option<&'static str>,
    last_symbol: Option<&'static str>,
    color: SystemColor,
    pub is_loading: bool,
    pub needs_attention: bool,
    pub has_indicator: bool,
    pub is_muted: bool,
    pub is_pinned: bool,
}

const SYMBOLS: [&str; 20] = [
    "leaf",
    "bolt",
    "star",
    "heart",
    "moon",
    "cloud",
    "flame",
    "drop",
    "snowflake",
    "hare",
    "tortoise",
    "bird",
    "fish",
    "ant",
    "ladybug",
    "tree",
    "camera",
    "guitars",
    "bicycle",
    "sailboat",
];
const COLORS: [SystemColor; 8] = [
    SystemColor::Blue,
    SystemColor::Green,
    SystemColor::Yellow,
    SystemColor::Orange,
    SystemColor::Red,
    SystemColor::Purple,
    SystemColor::Brown,
    SystemColor::Gray,
];

fn random(count: usize) -> usize {
    RandomState::new().hash_one(0) as usize % count
}

impl Tab {
    pub fn new() -> Self {
        thread_local! {
            static NEXT_NUMBER: Cell<u32> = const { Cell::new(1) };
        }
        let number = NEXT_NUMBER.replace(NEXT_NUMBER.get() + 1);
        Self {
            title: format!("Tab {number}"),
            symbol: Some(SYMBOLS[random(SYMBOLS.len())]),
            last_symbol: None,
            color: COLORS[random(COLORS.len())],
            is_loading: false,
            needs_attention: false,
            has_indicator: false,
            is_muted: false,
            is_pinned: false,
        }
    }

    fn toggle_icon(&mut self) {
        match self.symbol {
            Some(_) => self.last_symbol = self.symbol.take(),
            None => self.symbol = self.last_symbol,
        }
    }

    fn refresh_icon(&mut self) {
        let at = SYMBOLS.iter().position(|name| Some(*name) == self.symbol);
        let step = 1 + random(SYMBOLS.len() - 1);
        self.symbol = Some(SYMBOLS[(at.unwrap_or(0) + step) % SYMBOLS.len()]);
    }
}

/// Which tab actions make sense for the tab at `index`, given which tabs are pinned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct TabActions {
    close: bool,
    close_left: bool,
    close_right: bool,
    close_others: bool,
    move_to_new_window: bool,
}

impl TabActions {
    fn new(pinned: &[bool], index: usize) -> Self {
        let is_pinned = pinned[index];
        let close_left = !is_pinned && index > 0 && !pinned[index - 1];
        let close_right = pinned[index + 1..].contains(&false);
        Self {
            close: !is_pinned,
            close_left,
            close_right,
            close_others: close_left || close_right,
            move_to_new_window: !is_pinned && pinned.len() > 1,
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    Left,
    Right,
    Start,
    End,
}

/// Where a step takes the tab at `index`, which stays in the pinned or the unpinned part.
fn destination(pinned: &[bool], index: usize, step: Step) -> usize {
    let pinned_count = pinned.iter().filter(|is_pinned| **is_pinned).count();
    let (first, last) = match pinned[index] {
        true => (0, pinned_count - 1),
        false => (pinned_count, pinned.len() - 1),
    };
    match step {
        Step::Left => index.saturating_sub(1).max(first),
        Step::Right => (index + 1).min(last),
        Step::Start => first,
        Step::End => last,
    }
}

const MOVE_TO_NEW_WINDOW: &str = "tab-new-window";
const DUPLICATE: &str = "tab-duplicate";
const PIN: &str = "tab-pin";
const ICON: &str = "tab-icon";
const REFRESH_ICON: &str = "tab-refresh-icon";
const LOADING: &str = "tab-loading";
const ATTENTION: &str = "tab-attention";
const INDICATOR: &str = "tab-indicator";
const CLOSE_OTHERS: &str = "tab-close-others";
const CLOSE_LEFT: &str = "tab-close-left";
const CLOSE_RIGHT: &str = "tab-close-right";
const CLOSE: &str = "tab-close";
/// The items of `tab_items` in the menu bar, which every window updates by name.
const TAB_ITEMS: [&str; 12] = [
    MOVE_TO_NEW_WINDOW,
    DUPLICATE,
    PIN,
    ICON,
    REFRESH_ICON,
    LOADING,
    ATTENTION,
    INDICATOR,
    CLOSE_OTHERS,
    CLOSE_LEFT,
    CLOSE_RIGHT,
    CLOSE,
];

/// The key macOS calls Control. The kit's names are Linux's, where Ctrl stands for Command.
const CONTROL: &str = if cfg!(target_os = "macos") {
    "Super"
} else {
    "Ctrl"
};

/// The id, title and keys of the items that go through the tabs.
const PLACES: [(&str, &str, &str); 8] = [
    ("tab-previous", "Previous Tab", "Shift+Tab"),
    ("tab-next", "Next Tab", "Tab"),
    ("tab-first", "First Tab", "Home"),
    ("tab-last", "Last Tab", "End"),
    ("tab-left", "Move Tab Left", "Shift+Page_Up"),
    ("tab-right", "Move Tab Right", "Shift+Page_Down"),
    ("tab-start", "Move Tab to Start", "Shift+Home"),
    ("tab-end", "Move Tab to End", "Shift+End"),
];
const SWITCH: [&str; 10] = [
    "tab-1", "tab-2", "tab-3", "tab-4", "tab-5", "tab-6", "tab-7", "tab-8", "tab-9", "tab-10",
];

/// The actions on a tab, for the menu bar, the toolbar and the context menu; without a tab all are disabled.
fn tab_items(tab: Option<&Tab>, actions: TabActions) -> Vec<MenuItem> {
    let action = |id: &str, title: &'static str, enabled: bool| {
        MenuItem::action(id, title).with_enabled(tab.is_some() && enabled)
    };
    let toggle = |id: &str, title: &'static str, is_on: fn(&Tab) -> bool| {
        action(id, title, true).with_check(CheckState::Checkbox(tab.is_some_and(is_on)))
    };
    let shows_icon = tab.is_some_and(|tab| tab.symbol.is_some());
    let pin = match tab.is_some_and(|tab| tab.is_pinned) {
        true => "Unpin Tab",
        false => "Pin Tab",
    };
    vec![
        action(
            MOVE_TO_NEW_WINDOW,
            "Move to New Window",
            actions.move_to_new_window,
        ),
        action(DUPLICATE, "Duplicate", true),
        MenuItem::Separator,
        action(PIN, pin, true),
        MenuItem::Separator,
        toggle(ICON, "Icon", |tab| tab.symbol.is_some()),
        action(REFRESH_ICON, "Refresh Icon", shows_icon),
        MenuItem::Separator,
        toggle(LOADING, "Loading", |tab| tab.is_loading),
        toggle(ATTENTION, "Needs Attention", |tab| tab.needs_attention),
        toggle(INDICATOR, "Indicator", |tab| tab.has_indicator),
        MenuItem::Separator,
        action(CLOSE_OTHERS, "Close Other Tabs", actions.close_others),
        action(CLOSE_LEFT, "Close Tabs to the Left", actions.close_left),
        action(CLOSE_RIGHT, "Close Tabs to the Right", actions.close_right),
        action(CLOSE, "Close Tab", actions.close),
    ]
}

/// Adds the menus of the demo. Their items are disabled until a tab is in front.
pub fn commands(commands: Commands) -> Commands {
    let new_item = vec![
        MenuItem::action(NEW_TAB.id, "New Tab")
            .with_shortcut("Ctrl+T")
            .with_enabled(false),
        MenuItem::action(NEW_WINDOW.id, "New Tab View Window").with_shortcut("Ctrl+N"),
    ];
    let mut items = tab_items(None, TabActions::default());
    items.push(MenuItem::Separator);
    items.extend(PLACES.map(|(id, title, keys)| {
        MenuItem::action(id, title)
            .with_shortcut(format!("{CONTROL}+{keys}"))
            .with_enabled(false)
    }));
    let switch = SWITCH.iter().enumerate().map(|(index, id)| {
        MenuItem::action(*id, format!("Tab {}", index + 1))
            .with_shortcut(format!("Ctrl+{}", (index + 1) % 10))
            .with_enabled(false)
    });
    items.push(MenuItem::submenu("Switch to Tab", switch.collect()));
    commands
        .group(CommandGroup::replacing(
            CommandGroupPlacement::NewItem,
            new_item,
        ))
        .menu(Menu::new("Tab", items))
}

/// Keeps the menu bar of the tab's own window up to date.
fn use_tab_menu(items: &[MenuItem]) {
    use_menu_enabled(NEW_TAB.id, true);
    let actions = items
        .iter()
        .filter(|item| matches!(item, MenuItem::Action { .. }));
    for (id, item) in TAB_ITEMS.into_iter().zip(actions) {
        use_menu_update(id, item.clone(), |shown, item| *shown = item.clone());
    }
    for (id, ..) in PLACES {
        use_menu_enabled(id, HAS_ORDER);
    }
    for id in SWITCH {
        use_menu_enabled(id, HAS_ORDER);
    }
}

/// Opens `tab` in the window of `open`, as the last one or at `place`.
fn insert(open: &OpenWindowAction, tab: Tab, place: Option<usize>) {
    thread_local! {
        static ASKED: Cell<u32> = const { Cell::new(0) };
    }
    ASKED.set(ASKED.get() + 1);
    windows::expect(tab, place);
    open.open_value_in_tab(OneMore(ASKED.get()));
}

/// Does what the menu item `action` says to the tab `id`.
fn perform(action: &str, id: u32, mut tab: State<Tab>, open: &OpenWindowAction) {
    let order = windows::order(id);
    let pinned = windows::pinned(&order);
    let Some(index) = order.iter().position(|other| *other == id) else {
        return;
    };
    let pinned_count = pinned.iter().filter(|is_pinned| **is_pinned).count();
    let close = |matches: &dyn Fn(usize) -> bool| {
        for (at, other) in order.iter().enumerate() {
            if matches(at) && !pinned[at] {
                windows::close(*other);
            }
        }
    };
    let select = |at: usize| {
        if let Some(other) = order.get(at) {
            windows::select(*other);
        }
    };
    let step = |step| windows::move_to(id, destination(&pinned, index, step));
    match action {
        MOVE_TO_NEW_WINDOW => windows::move_to_new_window(id),
        DUPLICATE => {
            let copy = Tab {
                is_pinned: false,
                ..tab.peek().clone()
            };
            insert(open, copy, Some((index + 1).max(pinned_count)));
        }
        PIN => {
            let is_pinned = !pinned[index];
            tab.write().is_pinned = is_pinned;
            // A tab that is pinned goes last among the pinned ones, any other first after them.
            windows::move_to(id, pinned_count - usize::from(!is_pinned));
        }
        ICON => tab.write().toggle_icon(),
        REFRESH_ICON => tab.write().refresh_icon(),
        LOADING => tab.with_mut(|mut tab| tab.is_loading = !tab.is_loading),
        ATTENTION => tab.with_mut(|mut tab| tab.needs_attention = !tab.needs_attention),
        INDICATOR => tab.with_mut(|mut tab| tab.has_indicator = !tab.has_indicator),
        CLOSE_OTHERS => close(&|at| at != index),
        CLOSE_LEFT => close(&|at| at < index),
        CLOSE_RIGHT => close(&|at| at > index),
        CLOSE => close(&|at| at == index),
        "tab-previous" => select((index + order.len() - 1) % order.len()),
        "tab-next" => select((index + 1) % order.len()),
        "tab-first" => select(0),
        "tab-last" => select(order.len() - 1),
        "tab-left" => step(Step::Left),
        "tab-right" => step(Step::Right),
        "tab-start" => step(Step::Start),
        "tab-end" => step(Step::End),
        _ => {
            if let Some(at) = SWITCH.iter().position(|switch| *switch == action) {
                select(at);
            }
        }
    }
}

/// As wide as the kit's glass for a lone symbol.
const TOOLBAR_BUTTON: f32 = 38.0;

/// SF Symbols has a numbered square up to 50.
static COUNTS: LazyLock<Vec<String>> =
    LazyLock::new(|| (0..=50).map(|count| format!("{count}.square")).collect());

/// A toolbar button with a symbol that the kit does not have.
fn toolbar_button(title: impl Into<Cow<'static, str>>, symbol: &'static str) -> Button {
    let palette = Palette::current();
    let ink = match is_window_active() {
        true => palette.label,
        false => palette.tertiary_label,
    };
    Button::new(title)
        .label(move || {
            Image::system(Symbol::Named(symbol))
                .font_size(15.0)
                .color(ink)
                .cap_centered()
        })
        .width(Size::px(TOOLBAR_BUTTON))
        .style(|style| ButtonStyle {
            padding_x: 0.0,
            ..style
        })
}

/// What a tab shows: its colour and an editable title.
#[derive(PartialEq)]
struct TabDemo;

impl Component for TabDemo {
    fn render(&self) -> impl IntoElement {
        crate::commands::use_commands();
        let open = use_open_window();
        let controls = WindowControls::get();
        let (id, tab) = use_hook({
            let open = open.clone();
            move || {
                windows::register(move || {
                    // A new window starts with three tabs.
                    insert(&open, Tab::new(), None);
                    insert(&open, Tab::new(), None);
                })
            }
        });
        use_drop(move || windows::unregister(id));
        let title = use_state(|| tab.peek().title.clone());
        use_side_effect(move || {
            let mut tab = tab;
            let title = title.read().clone();
            if tab.peek().title != title {
                tab.write().title = title;
            }
        });
        use_side_effect(move || {
            controls.set_title(tab.read().title.clone());
            windows::soon(move || windows::update(id));
        });
        let mut width = use_state(|| 0.0f32);
        let is_narrow = *width.read() <= 600.0;
        let model = tab.read().clone();
        let order = windows::order(id);
        let count = order.len();
        let at = order.iter().position(|other| *other == id).unwrap_or(0);
        let items = tab_items(Some(&model), TabActions::new(&windows::pinned(&order), at));
        use_tab_menu(&items);
        let act = {
            let open = open.clone();
            Callback::new(move |action: String| {
                let open = open.clone();
                windows::soon(move || perform(&action, id, tab, &open));
            })
        };
        use_menu_action({
            let act = act.clone();
            move |action| act.call(action.to_owned())
        });

        let press = |action: fn(u32, &OpenWindowAction)| {
            let open = open.clone();
            move |_| {
                let open = open.clone();
                windows::soon(move || action(id, &open));
            }
        };
        let title_of_tabs = format!("View Open Tabs, {count}");
        let show_tabs = press(|id, _| windows::show_overview(id));
        // Only Apple's symbols have the number, which stands in where there is no room for the button of new tabs.
        let tabs = match COUNTS.get(count).filter(|_| is_narrow && HAS_ORDER) {
            Some(counted) => ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                toolbar_button(title_of_tabs, counted).on_press(show_tabs),
            ),
            None => ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                IconButton::new(Symbol::SquareGrid, title_of_tabs)
                    .disabled(!HAS_ORDER)
                    .on_press(show_tabs),
            ),
        };
        let mut bar = Titlebar::new().title(model.title).hairline(true).toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::Navigation,
                toolbar_button("New Window", "macwindow.badge.plus")
                    .on_press(press(|_, open| open.open(WINDOW))),
            )
            .help("New Window"),
        );
        if !is_narrow {
            bar = bar.toolbar(
                ToolbarItem::new(
                    ToolbarItemPlacement::PrimaryAction,
                    IconButton::new(Symbol::Plus, "New Tab")
                        .on_press(press(|_, open| insert(open, Tab::new(), None))),
                )
                .help("New Tab"),
            );
        }
        let bar = bar
            .toolbar(tabs.help("View Open Tabs"))
            .toolbar(ToolbarSpacer::fixed())
            .toolbar(
                ToolbarItem::new(
                    ToolbarItemPlacement::PrimaryAction,
                    MenuButton::system_image("Tab Actions", Symbol::Ellipsis, items.clone())
                        .menu_indicator(Visibility::Visible)
                        .on_activate(act.clone()),
                )
                .help("Tab Actions"),
            );
        let page = rect()
            .expanded()
            .center()
            .background(color(Rgba {
                a: 0.18,
                ..system(model.color)
            }))
            .context_menu(items, act)
            .child(
                TextField::new(title, "Title")
                    .size(ControlSize::Large)
                    .width(Size::px(220.0))
                    .auto_focus(true),
            );
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .child(under_bar(bar, page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_tabs_are_spared_and_stay_first() {
        let pinned = [true, true, false, false];
        assert_eq!(
            TabActions::new(&pinned, 1),
            TabActions {
                close_right: true,
                close_others: true,
                ..TabActions::default()
            }
        );
        assert_eq!(
            TabActions::new(&pinned, 3),
            TabActions {
                close: true,
                close_left: true,
                close_right: false,
                close_others: true,
                move_to_new_window: true,
            }
        );
        assert!(!TabActions::new(&pinned, 2).close_left);
        assert_eq!(destination(&pinned, 1, Step::Right), 1);
        assert_eq!(destination(&pinned, 2, Step::Left), 2);
        assert_eq!(destination(&pinned, 2, Step::End), 3);
        assert_eq!(destination(&pinned, 1, Step::Start), 0);
    }

    #[test]
    fn the_menu_bar_updates_every_tab_item() {
        let items = tab_items(None, TabActions::default());
        let ids = items.iter().filter_map(|item| match item {
            MenuItem::Action { id, .. } => Some(id.as_str()),
            _ => None,
        });
        assert!(ids.eq(TAB_ITEMS));
    }
}

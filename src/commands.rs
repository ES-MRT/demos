//! The menu bar, and what its items do in every window.

use bk::app::use_menu_action;
use bk::main_menu::use_submenu_items;
use bk::menu::{CheckState, MenuIcon, MenuItem};
use bk::prelude::*;

use crate::launch::{argument, set_appearance};

/// The item of the main window that moves the focus to the search field of the sidebar.
pub const FIND_PAGES: &str = "find-pages";
const APPEARANCE: &str = "appearance";
const COMPACT_WIDTH: &str = "toggle-compact-width";
const LOOKS: [(&str, &str); 3] = [
    ("appearance-system", "System"),
    ("appearance-light", "Light"),
    ("appearance-dark", "Dark"),
];

pub fn commands() -> Commands {
    use CommandGroupPlacement as Place;
    let symbol = |symbol| MenuIcon::System(symbol);
    Commands::new()
        .group(CommandGroup::replacing(
            Place::AppInfo,
            vec![
                MenuItem::action("window-open:about", "About BK-Demo")
                    .with_icon(symbol(Symbol::InfoCircle)),
            ],
        ))
        .group(CommandGroup::after(
            Place::TextEditing,
            vec![
                MenuItem::Separator,
                MenuItem::action(FIND_PAGES, "Find Pages")
                    .with_shortcut("Ctrl+F")
                    .with_icon(symbol(Symbol::MagnifyingGlass))
                    .with_enabled(false),
            ],
        ))
        .group(CommandGroup::before(
            Place::Toolbar,
            vec![
                MenuItem::submenu("Appearance", looks("System"))
                    .with_id(APPEARANCE)
                    // The compositor of Malaysia draws the glass of every app in the look of the desktop.
                    .with_enabled(cfg!(target_os = "macos")),
                MenuItem::action(COMPACT_WIDTH, "Toggle Compact Width")
                    .with_shortcut("Ctrl+Shift+M"),
                MenuItem::Separator,
                MenuItem::action("toggle-sidebar", "Hide Sidebar")
                    .with_shortcut("Ctrl+Super+S")
                    .with_icon(symbol(Symbol::SidebarLeft)),
            ],
        ))
        .group(CommandGroup::replacing(Place::SingleWindowList, Vec::new()))
        .group(CommandGroup::replacing(
            Place::Help,
            vec![
                MenuItem::action("window-open:shortcuts", "Keyboard Shortcuts")
                    .with_shortcut("Ctrl+/")
                    .with_icon(symbol(Symbol::Keyboard)),
            ],
        ))
}

fn looks(chosen: &str) -> Vec<MenuItem> {
    LOOKS
        .iter()
        .map(|(id, title)| {
            MenuItem::action(*id, *title).with_check(CheckState::Radio(*title == chosen))
        })
        .collect()
}

/// `None` follows the system.
fn is_dark(look: &str) -> Option<bool> {
    match look.to_lowercase().as_str() {
        "light" => Some(false),
        "dark" => Some(true),
        _ => None,
    }
}

/// Runs the items that every window has. Call it once at the root of a window.
pub fn use_commands() {
    let appearance = use_app_storage(APPEARANCE, String::from("System"));
    // `-appearance light|dark` wins at launch and is not kept.
    use_hook(|| {
        let look = argument(APPEARANCE).unwrap_or_else(|| appearance.peek().clone());
        set_appearance(is_dark(&look));
    });
    use_submenu_items(APPEARANCE, looks(&appearance.read()));
    let full_width = use_state(|| None::<f64>);
    use_menu_action(move |id| {
        if id == COMPACT_WIDTH {
            toggle_compact_width(full_width);
        } else if let Some((_, title)) = LOOKS.iter().find(|(look, _)| *look == id) {
            let mut kept = appearance;
            kept.set((*title).into());
            set_appearance(is_dark(title));
        }
    });
}

/// The width to change to and the full width to remember.
fn next_width(width: f64, full_width: Option<f64>) -> (f64, Option<f64>) {
    if width > 500.0 {
        (400.0, Some(width))
    } else {
        (full_width.unwrap_or(width), None)
    }
}

/// Makes the window narrow, or gives it its width back.
#[cfg(target_os = "macos")]
fn toggle_compact_width(mut full_width: State<Option<f64>>) {
    let Some(window) = objc2::MainThreadMarker::new()
        .and_then(|main| objc2_app_kit::NSApplication::sharedApplication(main).mainWindow())
    else {
        return;
    };
    let mut frame = window.frame();
    let (width, full) = next_width(frame.size.width, *full_width.peek());
    frame.size.width = width;
    full_width.set(full);
    window.setFrame_display_animate(frame, true, true);
}

#[cfg(not(target_os = "macos"))]
fn toggle_compact_width(mut full_width: State<Option<f64>>) {
    let size = *Platform::get().current_window().root_size.peek();
    let (width, full) = next_width(size.width.into(), *full_width.peek());
    full_width.set(full);
    bk::platform::WindowControls::get().set_content_size((width as u32, size.height as u32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_window_gets_its_width_back() {
        assert_eq!(next_width(1000.0, None), (400.0, Some(1000.0)));
        assert_eq!(next_width(400.0, Some(1000.0)), (1000.0, None));
        assert_eq!(next_width(450.0, None), (450.0, None));
    }

    #[test]
    fn only_light_and_dark_leave_the_system() {
        assert_eq!(is_dark("System"), None);
        assert_eq!(is_dark("dark"), Some(true));
    }
}

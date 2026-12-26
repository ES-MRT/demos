use bk::buttons::MenuButton;
use bk::menu::MenuItem;
use bk::prelude::*;
use bk::views::navigation_stack::{NavigationPath, NavigationStack};
use bk::views::table::Visibility;

use super::split_views::{is_escape, under_bar, window_page};
use crate::layout::{FirstControl, StatusPage, run_demo_button, use_first_focus};
use crate::page::{DemoWindow, Page};

/// Opens the demo of a stack of pages.
#[derive(PartialEq)]
pub struct NavigationViewPage;

impl Component for NavigationViewPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(
            Page::NavigationView,
            "NavigationStack, NavigationPath, MenuButton",
        )
        .note(
            "The stack and its slide come from the kit. The Back button, the Earlier Pages menu and \
            the Escape key are added here: Escape goes back, and closes the window on the first page.",
        )
        .child(run_demo_button("Run the Demo", move |_| {
            open.open_value(DemoWindow::NavigationView)
        }))
    }
}

/// The numbers of the pages from the second in the stack to the one itself.
type Route = Vec<u32>;

/// Pages that open each other, with a menu of the earlier ones.
#[derive(PartialEq)]
pub struct NavigationViewDemo;

impl Component for NavigationViewDemo {
    fn render(&self) -> impl IntoElement {
        let mut path = use_state(NavigationPath::<Route>::new);
        let wants_focus = use_first_focus();
        let window = use_dismiss_window();
        let route = path.read().clone().pop().unwrap_or_default();
        let bar = Titlebar::new()
            .title(format!("Page {}", route.last().unwrap_or(&1)))
            .subtitle("Navigation View Demo")
            .hairline(true);
        let bar = if route.is_empty() {
            bar
        } else {
            let pages = earlier(&route)
                .into_iter()
                .map(|(index, page)| MenuItem::action(index.to_string(), format!("Page {page}")))
                .collect();
            bar.toolbar(
                ToolbarItem::new(
                    ToolbarItemPlacement::Navigation,
                    IconButton::new(Symbol::ChevronLeft, "Back").on_press(move |_| {
                        path.write().pop();
                    }),
                )
                .help("Back"),
            )
            .toolbar(
                ToolbarItem::new(
                    ToolbarItemPlacement::PrimaryAction,
                    MenuButton::system_image("Earlier Pages", Symbol::Clock, pages)
                        .menu_indicator(Visibility::Visible)
                        .on_activate(move |index: String| {
                            if let Ok(index) = index.parse() {
                                path.write().truncate(index);
                            }
                        }),
                )
                .help("Earlier Pages"),
            )
        };
        rect()
            .expanded()
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if is_escape(&event) && path.write().pop().is_none() {
                    window.dismiss();
                }
            })
            .child(under_bar(
                bar,
                NavigationStack::new(
                    path,
                    page(path, Vec::new(), wants_focus),
                    move |route: &Route| page(path, route.clone(), wants_focus),
                ),
            ))
    }
}

/// The pages before the last of `route` and their place in the stack, the latest first.
fn earlier(route: &[u32]) -> Vec<(usize, u32)> {
    let before = &route[..route.len().saturating_sub(1)];
    std::iter::once(&1)
        .chain(before)
        .copied()
        .enumerate()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

fn page(mut path: State<NavigationPath<Route>>, route: Route, wants_focus: State<bool>) -> Element {
    let number = *route.last().unwrap_or(&1);
    let open = move |title: &'static str, next: u32| {
        let route = route.clone();
        run_demo_button(title, move |_| {
            // A second click while the next page slides in opens nothing.
            if path.peek().len() == route.len() {
                let mut route = route.clone();
                route.push(next);
                path.write().push(route);
            }
        })
        .into_element()
    };
    let content = match number {
        1 => vec![
            FirstControl {
                wants_focus,
                control: open("Open Page 2", 2),
            }
            .into_element(),
            open("Open Page 3", 3),
        ],
        2 => vec![open("Open Page 4", 4)],
        4 => vec![open("Open Page 3", 3)],
        _ => vec![
            Text::new(format!("Page {number}"))
                .font(LARGE_TITLE)
                .into_element(),
        ],
    };
    window_page(rect().expanded().center().spacing(18.0).children(content))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, label, open, press};

    #[test]
    fn the_menu_lists_the_latest_page_first() {
        assert_eq!(earlier(&[2]), [(0, 1)]);
        assert_eq!(earlier(&[2, 4, 3]), [(2, 4), (1, 2), (0, 1)]);
    }

    #[test]
    fn pages_open_each_other_and_escape_goes_back() {
        let mut window = open(|| NavigationViewDemo.into_element(), 480.0);
        click(&mut window, "Open Page 2");
        click(&mut window, "Open Page 4");
        assert!(label(&window, "Open Page 3").is_some());
        press(&mut window, NamedKey::Escape);
        assert!(label(&window, "Open Page 4").is_some());
        press(&mut window, NamedKey::Escape);
        assert!(label(&window, "Open Page 2").is_some());
    }
}

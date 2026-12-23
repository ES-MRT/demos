use bk::app::use_menu_action;
use bk::main_menu::{use_menu_enabled, use_menu_label};
use bk::prelude::*;
use bk::sidebar::{SidebarSection, is_emphasized, sidebar_control};
use bk::views::feedback::ContentUnavailableView;
use bk::views::toast::Toasts;
use ctdesign::{Font, SIDEBAR};
use torin::prelude::Position;

use crate::commands::{FIND_PAGES, use_commands};
use crate::launch::argument;
use crate::layout::{SelectableRows, is_window_active};
use crate::page::{DemoWindow, Page, matching};
use crate::pages::style_windows::{StripeBar, is_development};

pub fn main_window() -> Element {
    use_commands();
    let find = use_focus_state::<()>();
    use_menu_enabled(FIND_PAGES, true);
    use_menu_action(move |id| {
        if id == FIND_PAGES {
            find.set(Some(()));
        }
    });
    let open = use_open_window();
    use_side_effect(move || {
        let Some(name) = argument("window") else {
            return;
        };
        match DemoWindow::named(&name) {
            Some(demo) => open.open_value(demo),
            // `about`, `shortcuts` or `settings`.
            None => open.open(&name),
        }
    });
    let page = use_state(|| {
        argument("page")
            .and_then(|name| Page::named(&name))
            .unwrap_or(Page::Welcome)
    });
    let search = use_state(String::new);
    let current = *page.read();
    let groups = matching(&search.read());
    let is_active = is_window_active();

    let sidebar = Sidebar::new()
        // Where the system draws the lights; the rows then end under the search field, as in a SwiftUI sidebar.
        .traffic_lights(!cfg!(target_os = "macos"))
        .style(|style| SidebarStyle {
            lights_gap: style.lights_gap + 8.0,
            ..style
        })
        .searchable(
            rect()
                .width(Size::fill())
                .padding((0.0, 0.0, 8.0, 0.0))
                .child(
                    SearchField::new(search, "Find pages")
                        .style(move |style| SearchFieldStyle {
                            height: 29.0,
                            background: match is_active {
                                true => style.background,
                                false => ink(0.03, 0.124),
                            },
                            ..style
                        })
                        .focused(find, ()),
                ),
        )
        .maybe_child(
            groups
                .is_empty()
                .then(|| ContentUnavailableView::search(&search.read())),
        )
        .child(SelectableRows {
            selection: page,
            items: Callback::new(move |()| {
                let groups = matching(&search.peek());
                groups.into_iter().flat_map(|(_, pages)| pages).collect()
            }),
            id: Callback::new(|page: Page| page.title()),
            rows: groups
                .into_iter()
                .map(|(title, pages)| {
                    let items = pages
                        .into_iter()
                        .map(move |item| rect().key(item).child(Row { item, page }).into_element());
                    match title {
                        Some(title) => SidebarSection::new(title)
                            .style(move |style| SidebarSectionStyle {
                                title: match is_active {
                                    true => style.title,
                                    false => ink(0.314, 0.234),
                                },
                                ..style
                            })
                            .children(items)
                            .key(title)
                            .into_element(),
                        None => rect()
                            .width(Size::fill())
                            .padding((0.0, 0.0, 12.0, 0.0))
                            .children(items)
                            .into_element(),
                    }
                })
                .collect(),
        });

    let sidebar = rect().expanded().child(sidebar).child(
        rect()
            .position(Position::new_absolute().top(7.0).right(7.0))
            .layer(Layer::Overlay)
            .child(SidebarToggle),
    );

    let detail = rect()
        .expanded()
        .direction(Direction::Vertical)
        .background(bk::theme::color(Palette::current().content_background))
        .child(rect().key(("bar", current)).child(TitleBar(current)))
        .maybe_child(is_development().read().then_some(StripeBar))
        .child(
            // The toasts stay when the page changes.
            Toasts::new(
                rect()
                    .expanded()
                    .key(("page", current))
                    .child(current.content()),
            ),
        );

    let mut is_narrow = use_state(|| false);
    rect()
        .expanded()
        .on_sized(move |event: Event<SizedEventData>| {
            is_narrow.set_if_modified(event.area.width() <= 600.0)
        })
        .child(
            SplitView::new(sidebar, detail)
                .sidebar_width(230.0)
                .sidebar_visible(!*is_narrow.read()),
        )
        .into_element()
}

#[derive(PartialEq)]
struct TitleBar(Page);

impl Component for TitleBar {
    fn render(&self) -> impl IntoElement {
        // `-study YES` opens the popover at launch.
        let mut is_explaining = use_state(|| false);
        use_side_effect(move || {
            if argument("study").is_some() {
                is_explaining.set(true);
            }
        });
        let bar = Titlebar::new()
            .title(self.0.title())
            .with_sidebar(true)
            .hairline(true)
            .style(faded_title);
        let is_shown = sidebar_control().is_some_and(|control| control.occupied() > 0.0);
        use_menu_label(
            "toggle-sidebar",
            match is_shown {
                true => "Hide Sidebar",
                false => "Show Sidebar",
            },
        );
        let bar = match sidebar_control() {
            Some(control) if control.occupied() > 0.0 => {
                bar.toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)
            }
            _ => bar,
        };
        let study = self.0.study();
        let button = rect()
            .child(
                Button::new("How It Works")
                    .label(|| ExplainLabel)
                    .on_press(move |_| is_explaining.toggle()),
            )
            .popover(is_explaining, (340.0, 480.0), move || {
                study.map_or_else(|| rect().into_element(), IntoElement::into_element)
            });
        match study {
            Some(_) => bar.toolbar(ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                button,
            )),
            None => bar,
        }
    }
}

/// A page in the sidebar. The kit's row takes only its own symbols, so this one draws over the room it leaves.
#[derive(PartialEq)]
struct Row {
    item: Page,
    page: State<Page>,
}

impl Component for Row {
    fn render(&self) -> impl IntoElement {
        let mut has_scrolled = use_state(|| false);
        let palette = Palette::current();
        let is_active = is_window_active();
        let tint = if is_active && *self.page.read() == self.item && is_emphasized() {
            palette.on_accent
        } else if is_active {
            palette.accent
        } else {
            Rgba {
                a: palette.secondary_label.a * 0.35,
                ..palette.secondary_label
            }
        };
        let icon = SIDEBAR.app_icon as f32;
        // A page given at launch may be below the fold.
        let (list, item, is_selected) = (
            use_consume::<ScrollController>(),
            self.item,
            *self.page.peek() == self.item,
        );
        use_side_effect(move || {
            if is_selected && !*has_scrolled.peek() && list.geometry().content_size.1 > 0.0 {
                has_scrolled.set(true);
                list.scroll_to(
                    ScrollPosition::id(item.title(), Some(Alignment::Center)),
                    Animation::None,
                );
            }
        });
        rect()
            .width(Size::fill())
            .child(
                SidebarItem::new(self.item.title())
                    .tag(self.page, self.item)
                    // The rows of a SwiftUI list with labels are taller than Finder's, which the kit measured.
                    .style(move |style| SidebarItemStyle {
                        height: 32.25,
                        text_padding_x: style.padding_x + icon + style.spacing,
                        label: match is_active {
                            true => style.label,
                            false => ink(0.422, 0.353),
                        },
                        selected_font: Font {
                            weight: SIDEBAR.item_label_selected_weight,
                            ..style.selected_font
                        },
                        ..style
                    }),
            )
            .child(
                rect()
                    .position(
                        Position::new_absolute()
                            .left(SIDEBAR.item_padding_x as f32)
                            .top(0.0),
                    )
                    .width(Size::px(icon))
                    .height(Size::px(32.25))
                    .interactive(false)
                    .center()
                    .child(
                        Image::system(Symbol::Named(self.item.symbol()))
                            .font_size(13.0)
                            .image_scale(ImageScale::Large)
                            .font_weight(SymbolWeight::Medium)
                            .color(tint)
                            .cap_centered(),
                    ),
            )
            .id(self.item.title())
    }
}

/// The toolbar's own button hides once the sidebar takes it, as in SwiftUI's split view.
#[derive(PartialEq)]
pub struct SidebarToggle;

impl Component for SidebarToggle {
    fn render(&self) -> impl IntoElement {
        let control = sidebar_control();
        ToolGroup::new().child(
            IconButton::new(Symbol::SidebarLeft, "Hide Sidebar").on_press(move |_| {
                if let Some(control) = control {
                    control.toggle();
                }
            }),
        )
    }
}

/// Dims in an inactive window, as every toolbar item of AppKit.
#[derive(PartialEq)]
struct ExplainLabel;

impl Component for ExplainLabel {
    fn render(&self) -> impl IntoElement {
        let is_active = is_window_active();
        HStack::new()
            .spacing(6.0)
            .opacity(if is_active { 1.0 } else { 0.3 })
            .child(Image::system(Symbol::Named("book")).image_scale(ImageScale::Large))
            .child(Text::new("How It Works"))
    }
}

/// SwiftUI's title over a split view fades more than Finder's, which the kit measured, in an inactive window.
pub fn faded_title(style: TitlebarStyle) -> TitlebarStyle {
    match is_window_active() {
        true => style,
        false => TitlebarStyle {
            title: StateValue::new(ShapeStyle::Role(Role::TertiaryLabel)),
            ..style
        },
    }
}

/// Black or white this strong over the sidebar, as AppKit draws it in a window that is not in front.
fn ink(light: f32, dark: f32) -> StateValue<ShapeStyle> {
    let label = Palette::current().label;
    StateValue::new(ShapeStyle::Color(Rgba {
        a: if label.r > 0.5 { dark } else { light },
        ..label
    }))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bk::testing::TestWindow;

    use super::*;

    #[test]
    fn the_arrows_open_the_next_pages_and_show_their_rows() {
        const FRAME: Duration = Duration::from_millis(16);
        let app = Application::new("local.bk-demo.test").window("BK-Demo", main_window);
        let mut window = TestWindow::new(app, Size2D::new(1000.0, 720.0));
        window.runner.poll_n(FRAME, 12);
        let row = |window: &TestWindow, page: Page| {
            let areas = window.runner.find_many(|node, element| {
                let accessibility = element.accessibility();
                let builder = &accessibility.builder;
                (builder.role() == AccessibilityRole::ListItem
                    && builder.label() == Some(page.title()))
                .then(|| (node.layout().area, builder.is_selected() == Some(true)))
            });
            areas[0]
        };
        let (welcome, is_selected) = row(&window, Page::Welcome);
        assert!(is_selected);
        window
            .runner
            .click_cursor(welcome.center().to_f64().to_tuple());
        window.runner.poll_n(FRAME, 12);
        let pages: Vec<Page> = matching("")
            .into_iter()
            .flat_map(|(_, pages)| pages)
            .collect();
        // The title bar of the test window grows with the button of the pages after these.
        let last = pages.iter().position(|page| *page == Page::Animations);
        for page in &pages[1..=last.unwrap()] {
            window.runner.press_key(Key::Named(NamedKey::ArrowDown));
            window.runner.poll_n(FRAME, 12);
            let (area, is_selected) = row(&window, *page);
            assert!(is_selected, "{}", page.title());
            assert!(area.max_y() <= 720.0, "{} is below", page.title());
        }
        std::fs::create_dir_all("build/art").unwrap();
        window.runner.render_to_file("build/art/arrows.png");
    }
}

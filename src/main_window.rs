use bk::prelude::*;
use bk::sidebar::{SidebarSection, sidebar_control};
use bk::views::feedback::ContentUnavailableView;
use ctdesign::{Font, SIDEBAR};
use torin::prelude::Position;

use crate::launch::{argument, set_appearance};
use crate::page::{DemoWindow, Page, matching};
use crate::symbols::SystemImage;
use crate::toasts::Toasts;

pub fn main_window() -> Element {
    use_hook(|| {
        if let Some(look) = argument("appearance") {
            set_appearance(Some(look == "dark"));
        }
    });
    let open = use_open_window();
    use_side_effect(move || {
        if let Some(demo) = argument("window").and_then(|name| DemoWindow::named(&name)) {
            open.open_value(demo);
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

    let sidebar = Sidebar::new()
        .traffic_lights(true)
        .style(|style| SidebarStyle {
            lights_gap: style.lights_gap + 8.0,
            ..style
        })
        .searchable(
            rect()
                .width(Size::fill())
                .padding((0.0, 0.0, 8.0, 0.0))
                .child(
                    SearchField::new(search, "Find pages").style(|style| SearchFieldStyle {
                        height: 29.0,
                        ..style
                    }),
                ),
        )
        .maybe_child(
            groups
                .is_empty()
                .then(|| ContentUnavailableView::search(&search.read())),
        )
        .children(groups.into_iter().map(|(title, pages)| {
            let items = pages
                .into_iter()
                .map(move |item| rect().key(item).child(Row { item, page }).into_element());
            match title {
                Some(title) => SidebarSection::new(title)
                    .children(items)
                    .key(title)
                    .into_element(),
                None => rect()
                    .width(Size::fill())
                    .padding((0.0, 0.0, 12.0, 0.0))
                    .children(items)
                    .into_element(),
            }
        }));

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
        .child(
            rect()
                .expanded()
                .key(("page", current))
                .child(Toasts(current.content())),
        );

    SplitView::new(sidebar, detail)
        .sidebar_width(230.0)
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
            .hairline(true);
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
                    .label(|| {
                        HStack::new()
                            .spacing(6.0)
                            .child(SystemImage::new("book").image_scale(ImageScale::Large))
                            .child(Text::new("How It Works"))
                    })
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
        let palette = Palette::current();
        let is_active = palette.accent == Palette::system().accent;
        let tint = if is_active {
            palette.accent
        } else {
            Rgba {
                a: palette.secondary_label.a * 0.5,
                ..palette.secondary_label
            }
        };
        let icon = SIDEBAR.app_icon as f32;
        rect()
            .width(Size::fill())
            .child(
                SidebarItem::new(self.item.title())
                    .tag(self.page, self.item)
                    // The rows of a SwiftUI list with labels are taller than Finder's, which the kit measured.
                    .style(move |style| SidebarItemStyle {
                        height: 32.25,
                        text_padding_x: style.padding_x + icon + style.spacing,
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
                        SystemImage::new(self.item.symbol())
                            .font(13.0)
                            .image_scale(ImageScale::Large)
                            .font_weight(SymbolWeight::Medium)
                            .color(tint)
                            .centered(),
                    ),
            )
    }
}

/// The toolbar's own button hides once the sidebar takes it, as in SwiftUI's split view.
#[derive(PartialEq)]
struct SidebarToggle;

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

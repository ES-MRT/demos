//! What the demo of the styles opens or puts on another window.

use bk::canvas::{Canvas, CanvasContext};
use bk::prelude::*;
use bk::views::navigation_stack::{NavigationPath, NavigationStack};
use bk::views::split::{NarrowSidebar, SidebarLayout};
use bk::views::table::Visibility;
use ctdesign::SYSTEM_COLORS;
use skia_safe::{Paint, PathBuilder};
use torin::prelude::Position;

use super::split_views::{Unavailable, under_bar, window_page};
use crate::layout::{SelectableRows, is_window_active};

/// Under this width the kit's split view needs its sidebar over the detail.
const COLUMNS_FIT: f32 = 600.0;

/// A split view with a status page in each column. A narrow window floats the first over the second.
#[derive(PartialEq)]
pub struct StatusPagesDemo;

impl Component for StatusPagesDemo {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let mut shows_sidebar = use_state(|| true);
        let shown = *shows_sidebar.read();
        let is_narrow = *width.read() <= 450.0;
        let bar = Titlebar::new()
            .title("Status Pages")
            .toolbar_background_visibility(Visibility::Hidden)
            .toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)
            .toolbar(sidebar_toggle(shows_sidebar));
        // SwiftUI's text breaks before it comes near the edges.
        let inset = if is_narrow { 15.0 } else { 23.0 };
        let regular = rect()
            .expanded()
            .padding((0.0, inset))
            .on_press(move |_| {
                if is_narrow {
                    shows_sidebar.set_if_modified(false);
                }
            })
            .child(
                Unavailable::new("Regular", "hand.wave")
                    .description("ContentUnavailableView fills an empty window or pane.")
                    .actions(
                        Button::new("Button")
                            .size(ControlSize::Large)
                            .style(|style| ButtonStyle {
                                shape: Shape::Capsule,
                                ..style
                            }),
                    ),
            );
        let content = if *width.read() == 0.0 {
            rect().into_element()
        } else if is_narrow {
            under_bar(
                bar,
                rect()
                    .expanded()
                    .child(regular)
                    .maybe_child(shown.then(FloatingPane::default)),
            )
        } else {
            SplitView::new(
                Pane {
                    content: Compact.into_element(),
                },
                under_bar(bar.with_sidebar(true), regular),
            )
            .sidebar_width(220.0)
            .sidebar_range(180.0, 260.0)
            .narrow_sidebar(narrow_sidebar(*width.read()))
            .sidebar_visible(shown)
            .on_layout(move |layout: SidebarLayout| shows_sidebar.set_if_modified(layout.visible))
            .into_element()
        };
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .child(content)
    }
}

fn narrow_sidebar(width: f32) -> NarrowSidebar {
    match width <= COLUMNS_FIT {
        true => NarrowSidebar::Overlay,
        false => NarrowSidebar::Push,
    }
}

/// The button before the title, lit while the sidebar shows.
fn sidebar_toggle(mut shows_sidebar: State<bool>) -> ToolbarItem {
    let shown = *shows_sidebar.read();
    ToolbarItem::new(
        ToolbarItemPlacement::Navigation,
        IconButton::new(Symbol::SidebarLeft, "Sidebar")
            .style(move |style| match shown {
                true => IconButtonStyle {
                    background: StateValue::new(ShapeStyle::Color(Rgba {
                        a: 0.12,
                        ..Palette::current().label
                    })),
                    ..style
                },
                false => style,
            })
            .on_press(move |_| shows_sidebar.toggle()),
    )
    .help(match shown {
        true => "Hide Sidebar",
        false => "Show Sidebar",
    })
}

/// The narrow layout's sidebar, on glass over the content.
#[derive(PartialEq, Default)]
struct FloatingPane;

impl Component for FloatingPane {
    fn render(&self) -> impl IntoElement {
        rect()
            .position(Position::new_absolute().top(0.0).left(0.0))
            .layer(Layer::Overlay)
            .height(Size::percent(100.0))
            .padding(8.0)
            .child(
                rect()
                    .width(Size::px(220.0))
                    .height(Size::fill())
                    .child(Compact)
                    .glass_effect(
                        Glass::REGULAR,
                        Shape::RoundedRectangle {
                            radius: 16.0,
                            style: CornerStyle::Continuous,
                        },
                    ),
            )
    }
}

/// A status page in smaller text styles.
#[derive(PartialEq)]
struct Compact;

impl Component for Compact {
    fn render(&self) -> impl IntoElement {
        rect()
            .expanded()
            .center()
            .padding(16.0)
            .spacing(8.0)
            .child(
                Image::system(Symbol::Named("hand.wave"))
                    .font_size(26.0)
                    .color(Palette::current().secondary_label),
            )
            .child(
                Text::new("Compact")
                    .font(HEADLINE)
                    .a11y_role(AccessibilityRole::Heading),
            )
            .child(
                Text::new("Smaller text styles fit a sidebar or a popover.")
                    .font(CALLOUT)
                    .width(Size::fill())
                    .text_align(TextAlign::Center)
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
            )
            .child(
                rect()
                    .padding((4.0, 0.0, 0.0, 0.0))
                    .child(Button::new("Button").style(|style| ButtonStyle {
                        shape: Shape::Capsule,
                        ..style
                    })),
            )
    }
}

/// The sidebar of a split view with one view as large as its room under the bar.
#[derive(PartialEq)]
struct Pane {
    content: Element,
}

impl Component for Pane {
    fn render(&self) -> impl IntoElement {
        let mut height = use_state(|| 0.0f32);
        // A sidebar scrolls its content, so this has to stay lower than the room below the bar.
        let room = (*height.read() - 60.0).max(0.0);
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                height.set_if_modified(event.area.height())
            })
            .child(
                Sidebar::new()
                    .traffic_lights(true)
                    .style(|style| SidebarStyle {
                        padding_x: 0.0,
                        ..style
                    })
                    .child(
                        rect()
                            .width(Size::fill())
                            .height(Size::px(room))
                            // Between the middle of the window and that of the room below the bar, as SwiftUI's.
                            .padding((8.0, 0.0, 0.0, 0.0))
                            .child(self.content.clone()),
                    ),
            )
    }
}

const ITEMS: std::ops::RangeInclusive<u32> = 1..=5;

/// A list with the look of a sidebar, which a narrow window turns into a stack of two pages.
#[derive(PartialEq)]
pub struct SidebarStyleDemo;

impl Component for SidebarStyleDemo {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let mut selection = use_state(|| 1u32);
        let mut path = use_state(NavigationPath::<u32>::new);
        let is_open = !path.read().is_empty();
        let bar = Titlebar::new().title("Sidebar").hairline(true);
        let title_ink = match is_window_active() {
            true => Role::Label,
            false => Role::TertiaryLabel,
        };
        let content = if *width.read() == 0.0 {
            rect().into_element()
        } else if *width.read() <= 400.0 {
            let bar = match is_open {
                true => bar.toolbar(
                    ToolbarItem::new(
                        ToolbarItemPlacement::Navigation,
                        IconButton::new(Symbol::ChevronLeft, "Back").on_press(move |_| {
                            path.write().pop();
                        }),
                    )
                    .help("Back"),
                ),
                false => bar,
            };
            let ink = match is_window_active() {
                true => Role::Label,
                false => Role::SecondaryLabel,
            };
            // The kit's sidebar, whose own colour is not public.
            let backdrop = match bk::theme::resolved().scheme.is_dark() {
                true => Rgba::rgb8(0x34, 0x34, 0x36),
                false => Rgba::rgb8(0xe5, 0xe5, 0xe7),
            };
            let bar = match is_open {
                true => bar,
                false => bar.style(move |style| TitlebarStyle {
                    background: StateValue::new(ShapeStyle::Color(backdrop)),
                    close_only_background: StateValue::new(ShapeStyle::Color(backdrop)),
                    ..style
                }),
            };
            let rows = rect()
                .expanded()
                .padding(10.0)
                .background(color(backdrop))
                .children(ITEMS.map(|item| {
                    Button::new(format!("Item {item}"))
                        .width(Size::fill())
                        .label(move || {
                            rect()
                                .width(Size::fill())
                                .child(Text::new(format!("Item {item}")))
                        })
                        .style(move |style| ButtonStyle {
                            height: 32.0,
                            padding_x: 6.0,
                            label: StateValue::new(ShapeStyle::Role(ink)),
                            ..style.borderless()
                        })
                        .on_press(move |_| {
                            selection.set(item);
                            path.write().push(item);
                        })
                }));
            under_bar(
                bar,
                NavigationStack::new(path, rows, |_| window_page(sidebar_detail())),
            )
        } else {
            SplitView::new(
                Sidebar::new()
                    .traffic_lights(true)
                    .style(|style| SidebarStyle {
                        lights_gap: style.lights_gap - 10.0,
                        ..style
                    })
                    .child(SelectableRows {
                        selection,
                        items: Callback::new(|()| ITEMS.collect()),
                        id: Callback::new(|_| ""),
                        rows: ITEMS
                            .map(|item| {
                                SidebarItem::new(format!("Item {item}"))
                                    .tag(selection, item)
                                    .style(|style| SidebarItemStyle {
                                        height: 32.0,
                                        ..style
                                    })
                                    .into_element()
                            })
                            .collect(),
                    }),
                under_bar(
                    // As low as a bar without a toolbar, which the kit draws with room for the lights before its title.
                    rect()
                        .width(Size::fill())
                        .child(
                            bar.shows_title(false)
                                .toolbar_removing(ToolbarDefaultItemKind::SidebarToggle),
                        )
                        .child(
                            rect()
                                .position(Position::new_absolute().top(0.0).left(14.0))
                                .height(Size::px(32.0))
                                .main_align(Alignment::Center)
                                .interactive(false)
                                .child(
                                    Text::new("Sidebar")
                                        .font(HEADLINE)
                                        .foreground_style(ShapeStyle::Role(title_ink)),
                                ),
                        ),
                    sidebar_detail(),
                ),
            )
            .sidebar_width(190.0)
            .sidebar_range(140.0, 240.0)
            .narrow_sidebar(narrow_sidebar(*width.read()))
            .into_element()
        };
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .child(content)
    }
}

fn sidebar_detail() -> Unavailable {
    Unavailable::new("Sidebar", "sidebar.left").description(
        "Sidebar gives SidebarItem rows the look of a sidebar. It works with plain rows and sections.",
    )
}

thread_local! {
    static IS_DEVELOPMENT: State<bool> = State::create_global(false);
}

/// Whether the main window is marked as a development version. It outlives the demo's window.
pub fn is_development() -> State<bool> {
    IS_DEVELOPMENT.with(|state| *state)
}

/// Marks a window as a development version, under its toolbar.
#[derive(PartialEq)]
pub struct StripeBar;

impl Component for StripeBar {
    fn render(&self) -> impl IntoElement {
        let orange = color(SYSTEM_COLORS[SystemColor::Orange as usize]);
        rect()
            .width(Size::fill())
            .height(Size::px(10.0))
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Development version")
            .child(Canvas::new(0, move |context: &mut CanvasContext| {
                let height = context.height;
                let mut paint = Paint::default();
                paint.set_color(orange).set_anti_alias(true);
                let mut x = -height;
                while x < context.width {
                    let mut stripe = PathBuilder::new();
                    stripe
                        .move_to((x, height))
                        .line_to((x + height, 0.0))
                        .line_to((x + height + 10.0, 0.0))
                        .line_to((x + 10.0, height));
                    context.canvas.draw_path(&stripe.detach(), &paint);
                    x += 20.0;
                }
            }))
    }
}

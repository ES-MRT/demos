use bk::gesture::{DragGesture, DragValue};
use bk::prelude::*;
use bk::sidebar::sidebar_control;
use bk::views::navigation_stack::{NavigationPath, NavigationStack};
use bk::views::split::{NarrowSidebar, SidebarLayout};
use torin::prelude::{Gaps, Position};

use crate::layout::{FirstControl, StatusPage, run_demo_button, use_first_focus};
use crate::page::{DemoWindow, Page};

/// The widest window with the narrow layout.
const COMPACT: f32 = 400.0;
/// The kit keeps a window as wide as its columns, up to 596 points here. A window this narrow hides its sidebar, so it
/// can go on to the narrow layout.
const COLUMNS_FIT: f32 = 600.0;
const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

/// Opens the two demos of a sidebar next to its content.
#[derive(PartialEq)]
pub struct SplitViewsPage;

impl Component for SplitViewsPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        let other = open.clone();
        StatusPage::new(Page::SplitViews, "SplitView, inspector, NavigationStack")
            .note(
                "The kit's split view does not turn into a stack in a narrow window, and its sidebar \
                cannot change sides. Here a narrow window uses a NavigationStack or a floating panel, \
                and the sidebar on the right is an inspector.",
            )
            .child(
                rect()
                    .spacing(18.0)
                    .cross_align(Alignment::Center)
                    .child(run_demo_button("Navigation Split View", move |_| {
                        open.open_value(DemoWindow::NavigationSplit)
                    }))
                    .child(run_demo_button("Overlay Split View", move |_| {
                        other.open_value(DemoWindow::OverlaySplit)
                    })),
            )
    }
}

/// A sidebar and its content, which become a stack of two pages in a narrow window.
#[derive(PartialEq)]
pub struct NavigationSplitDemo;

impl Component for NavigationSplitDemo {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let mut path = use_state(NavigationPath::<()>::new);
        let is_compact = *width.read() <= COMPACT;
        let shows_content = !path.read().is_empty();
        let content = if *width.read() == 0.0 {
            rect().into_element()
        } else if is_compact {
            let bar = if shows_content {
                Titlebar::new().title("Content").hairline(true).toolbar(
                    ToolbarItem::new(
                        ToolbarItemPlacement::Navigation,
                        IconButton::new(Symbol::ChevronLeft, "Back").on_press(move |_| {
                            path.write().pop();
                        }),
                    )
                    .help("Back"),
                )
            } else {
                Titlebar::new()
                    .title("Navigation Split View")
                    .hairline(true)
            };
            let stack =
                NavigationStack::new(
                    path,
                    window_page(Unavailable::new("Sidebar", "sidebar.left").actions(
                        run_demo_button("Open Content", move |_| {
                            if path.peek().is_empty() {
                                path.write().push(());
                            }
                        }),
                    )),
                    |()| window_page(content_pane()),
                );
            under_bar(bar, stack)
        } else {
            SplitView::new(
                SplitSidebar(Unavailable::new("Sidebar", "sidebar.left").into_element()),
                under_bar(DetailBar("Navigation Split View"), content_pane()),
            )
            .sidebar_width(200.0)
            .sidebar_range(180.0, 280.0)
            .narrow_sidebar(narrow_sidebar(*width.read()))
            .into_element()
        };
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if is_escape(&event) && is_compact && shows_content {
                    path.write().pop();
                }
            })
            .child(content)
    }
}

/// A sidebar on either side, which floats over its content in a narrow window.
#[derive(PartialEq)]
pub struct OverlaySplitDemo;

impl Component for OverlaySplitDemo {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let mut is_shown = use_state(|| true);
        let side = use_state(|| 0usize);
        let wants_focus = use_first_focus();
        let inspector_width = use_state(|| 220.0f32);
        let is_leading = *side.read() == 0;
        let shown = *is_shown.read();
        let bar = Titlebar::new().title("Overlay Split View").hairline(true);
        let content = if *width.read() == 0.0 {
            rect().into_element()
        } else if *width.read() <= COMPACT {
            let placement = if is_leading {
                ToolbarItemPlacement::Navigation
            } else {
                ToolbarItemPlacement::PrimaryAction
            };
            under_bar(
                bar.toolbar(sidebar_toggle(placement, is_leading, is_shown)),
                Floating {
                    side,
                    wants_focus,
                    is_shown,
                    width: *width.read(),
                },
            )
        } else if is_leading {
            SplitView::new(
                SplitSidebar(SidebarPane { side, wants_focus }.into_element()),
                under_bar(DetailBar("Overlay Split View"), content_pane()),
            )
            .sidebar_width(220.0)
            .sidebar_range(180.0, 280.0)
            .narrow_sidebar(narrow_sidebar(*width.read()))
            .sidebar_visible(shown)
            .on_layout(move |layout: SidebarLayout| is_shown.set_if_modified(layout.visible))
            .into_element()
        } else {
            rect()
                .expanded()
                .child(under_bar(
                    bar.toolbar(sidebar_toggle(
                        ToolbarItemPlacement::PrimaryAction,
                        false,
                        is_shown,
                    )),
                    content_pane(),
                ))
                .inspector(
                    SidebarPane { side, wants_focus },
                    shown && *width.read() > COLUMNS_FIT,
                )
                .inspector_column_width(180.0, 280.0, inspector_width)
                .into_element()
        };
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                let new = event.area.width();
                if new == *width.peek() {
                    return;
                }
                let was_compact = *width.peek() > 0.0 && *width.peek() <= COMPACT;
                if was_compact != (new <= COMPACT) {
                    is_shown.set(new > COMPACT);
                }
                width.set(new);
            })
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if is_escape(&event) && *width.peek() <= COMPACT && shown {
                    is_shown.set(false);
                }
            })
            .child(content)
    }
}

/// The narrow layout: the sidebar floats over the dimmed content.
#[derive(PartialEq)]
struct Floating {
    side: State<usize>,
    wants_focus: State<bool>,
    is_shown: State<bool>,
    width: f32,
}

impl Component for Floating {
    fn render(&self) -> impl IntoElement {
        const PANEL: f32 = 260.0;
        const MARGIN: f32 = 8.0;
        let (width, mut is_shown) = (self.width, self.is_shown);
        let is_leading = *self.side.read() == 0;
        let shown = *is_shown.read();
        let progress = use_animated(f32::from(shown), SNAPPY);
        let hidden = (1.0 - progress) * (PANEL + 2.0 * MARGIN);
        let edge = Position::new_absolute().top(MARGIN);
        let position = if is_leading {
            edge.left(MARGIN - hidden)
        } else {
            edge.right(MARGIN - hidden)
        };
        rect()
            .expanded()
            .overflow(Overflow::Clip)
            .simultaneous_gesture(DragGesture::new().minimum_distance(10.0).on_ended(
                move |drag: DragValue| {
                    if let Some(shown) = dragged(
                        shown,
                        is_leading,
                        drag.start_location.0,
                        drag.translation.0,
                        width,
                    ) {
                        is_shown.set(shown);
                    }
                },
            ))
            .child(
                rect()
                    .expanded()
                    .interactive(!shown)
                    .accessibility_hidden(shown)
                    .child(content_pane()),
            )
            .maybe_child((progress > 0.0).then(|| {
                cover()
                    .layer(Layer::Overlay)
                    .background(Color::from_af32rgb(0.3 * progress.clamp(0.0, 1.0), 0, 0, 0))
                    .interactive(shown)
                    .on_pointer_press(move |_| is_shown.set(false))
            }))
            .maybe_child((progress > 0.0).then(|| {
                rect()
                    .position(position)
                    .layer(Layer::Overlay)
                    .width(Size::px(PANEL))
                    .height(Size::percent(100.0))
                    .padding(Gaps::new(0.0, 0.0, 2.0 * MARGIN, 0.0))
                    .interactive(shown)
                    .a11y_role(AccessibilityRole::Dialog)
                    .a11y_alt("Sidebar")
                    .a11y_builder(|node| node.set_modal())
                    .child(
                        rect()
                            .width(Size::px(PANEL))
                            .height(Size::fill())
                            .child(SidebarPane {
                                side: self.side,
                                wants_focus: self.wants_focus,
                            })
                            .glass_effect(
                                Glass::REGULAR,
                                Shape::RoundedRectangle {
                                    radius: 18.0,
                                    style: CornerStyle::Continuous,
                                },
                            ),
                    )
            }))
    }
}

/// Whether a drag shows or hides the sidebar: in from the window's edge, or back to it.
fn dragged(shown: bool, is_leading: bool, start: f32, moved: f32, width: f32) -> Option<bool> {
    let inward = if is_leading { moved } else { -moved };
    let from_edge = if is_leading {
        start < 24.0
    } else {
        start > width - 24.0
    };
    match shown {
        true if inward < -40.0 => Some(false),
        false if inward > 40.0 && from_edge => Some(true),
        _ => None,
    }
}

#[derive(PartialEq)]
struct SidebarPane {
    side: State<usize>,
    wants_focus: State<bool>,
}

impl Component for SidebarPane {
    fn render(&self) -> impl IntoElement {
        let symbol = if *self.side.read() == 0 {
            "sidebar.left"
        } else {
            "sidebar.right"
        };
        let is_active = crate::layout::is_window_active();
        Unavailable::new("Sidebar", symbol).actions(FirstControl {
            wants_focus: self.wants_focus,
            control: SegmentedControl::new("Sidebar Position", self.side)
                .segment("Start")
                .segment("End")
                .size(ControlSize::Large)
                .style(move |style| SegmentedControlStyle {
                    equal_segments: true,
                    selected: match is_active {
                        true => style.selected,
                        false => StateValue::new(ShapeStyle::Color(Rgba {
                            a: 0.11,
                            ..Palette::current().label
                        })),
                    },
                    ..style
                })
                .into_element(),
        })
    }
}

fn content_pane() -> Unavailable {
    Unavailable::new("Content", "doc.text")
}

/// The split view brings its own sidebar button; the other layouts need this one.
fn sidebar_toggle(
    placement: ToolbarItemPlacement,
    is_leading: bool,
    mut is_shown: State<bool>,
) -> ToolbarItem {
    let symbol = if is_leading {
        Symbol::SidebarLeft
    } else {
        Symbol::SidebarRight
    };
    let shown = *is_shown.read();
    ToolbarItem::new(
        placement,
        IconButton::new(symbol, "Toggle Sidebar")
            .style(move |style| {
                if !shown {
                    return style;
                }
                IconButtonStyle {
                    background: StateValue::new(ShapeStyle::Color(Rgba {
                        a: 0.12,
                        ..Palette::current().label
                    })),
                    ..style
                }
            })
            .on_press(move |_| {
                with_animation(SNAPPY, || is_shown.toggle());
            }),
    )
    .help("Toggle Sidebar")
}

/// The sidebar of a split view, with the button that hides it.
#[derive(PartialEq)]
struct SplitSidebar(Element);

impl Component for SplitSidebar {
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
                Sidebar::new().traffic_lights(true).child(
                    rect()
                        .width(Size::fill())
                        .height(Size::px(room))
                        .offset_y(4.0)
                        .child(self.0.clone()),
                ),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(7.0).right(7.0))
                    .layer(Layer::Overlay)
                    .child(HideSidebar),
            )
    }
}

#[derive(PartialEq)]
struct HideSidebar;

impl Component for HideSidebar {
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

fn narrow_sidebar(width: f32) -> NarrowSidebar {
    if width <= COLUMNS_FIT {
        NarrowSidebar::Overlay
    } else {
        NarrowSidebar::Push
    }
}

/// The bar over the detail of a split view. Its own sidebar button shows only while the sidebar is hidden.
#[derive(PartialEq)]
struct DetailBar(&'static str);

impl Component for DetailBar {
    fn render(&self) -> impl IntoElement {
        let bar = Titlebar::new()
            .title(self.0)
            .with_sidebar(true)
            .hairline(true)
            .style(crate::main_window::faded_title);
        match sidebar_control() {
            Some(control) if control.occupied() > 0.0 => {
                bar.toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)
            }
            _ => bar,
        }
    }
}

/// A demo window: its bar with a line under it, and its content.
pub fn under_bar(bar: impl IntoElement, content: impl IntoElement) -> Element {
    window_page(
        rect()
            .expanded()
            // Over the content, which would cover the bar's line.
            .child(rect().layer(Layer::Overlay).child(bar))
            .child(rect().expanded().child(content)),
    )
}

/// `content` on the window's background, which hides the page below it in a stack.
pub fn window_page(content: impl IntoElement) -> Element {
    rect()
        .expanded()
        .background(color(Palette::current().content_background))
        .child(content)
        .into_element()
}

/// A view as large as its parent, over the views before it.
pub fn cover() -> Rect {
    rect()
        .position(Position::new_absolute().top(0.0).left(0.0))
        // Freya's fill is only the room that the views before leave.
        .width(Size::percent(100.0))
        .height(Size::percent(100.0))
}

pub fn is_escape(event: &Event<KeyboardEventData>) -> bool {
    event.key == Key::Named(NamedKey::Escape)
}

/// The kit's `ContentUnavailableView` with a system symbol, which the kit's own does not take.
#[derive(Clone, PartialEq)]
pub struct Unavailable {
    title: &'static str,
    symbol: &'static str,
    description: Option<&'static str>,
    actions: Option<Element>,
}

impl Unavailable {
    pub fn new(title: &'static str, symbol: &'static str) -> Self {
        Self {
            title,
            symbol,
            description: None,
            actions: None,
        }
    }

    pub fn description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_element());
        self
    }
}

impl Component for Unavailable {
    fn render(&self) -> impl IntoElement {
        let style = ContentUnavailableViewStyle::tengen();
        let palette = Palette::current();
        let below = |gap: f32, view: Element| {
            rect()
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .margin(Gaps::new(gap, 0.0, 0.0, 0.0))
                .child(view)
        };
        rect()
            .expanded()
            .center()
            .padding((0.0, 20.0))
            .child(
                rect().height(Size::px(style.symbol_line)).center().child(
                    Image::system(Symbol::Named(self.symbol))
                        .font_size(36.0)
                        .color(palette.tertiary_label),
                ),
            )
            .child(below(
                style.symbol_gap - 2.0,
                Text::new(self.title)
                    .font(style.title_font)
                    .color(color(palette.secondary_label))
                    .into_element(),
            ))
            .maybe_child(self.description.map(|description| {
                below(
                    style.description_gap,
                    Text::new(description)
                        .font(style.description_font)
                        .text_align(TextAlign::Center)
                        .width(Size::fill())
                        // SwiftUI breaks a longer line.
                        .max_width(Size::px(360.0))
                        .color(color(palette.secondary_label))
                        .into_element(),
                )
            }))
            .maybe_child(
                self.actions
                    .clone()
                    .map(|actions| below(style.actions_gap, actions)),
            )
            // SwiftUI's title is two points nearer to the symbol than the kit's, which stays where it is.
            .child(rect().height(Size::px(2.0)))
    }
}

/// Drives a page or a demo in Freya's test runner.
#[cfg(test)]
pub mod driver {
    use std::time::Duration;

    use bk::prelude::*;
    use bk::testing::TestWindow;

    const FRAME: Duration = Duration::from_millis(16);

    pub fn open(page: fn() -> Element, width: f32) -> TestWindow {
        let app = Application::new("local.bk-demo.test").window("Page", page);
        let mut window = TestWindow::new(app, Size2D::new(width, 660.0));
        settle(&mut window);
        window
    }

    /// Lets every spring end; the kit's springs read the real time.
    pub fn settle(window: &mut TestWindow) {
        for _ in 0..70 {
            window.runner.poll(FRAME, FRAME);
        }
    }

    /// The middle of the label that says `text`.
    pub fn label(window: &TestWindow, text: &str) -> Option<(f64, f64)> {
        window.runner.find(|node, element| {
            let label = freya_core::elements::label::Label::try_downcast(element)?;
            (label.text == text).then(|| node.layout().area.center().to_f64().to_tuple())
        })
    }

    pub fn click(window: &mut TestWindow, text: &str) {
        let place = label(window, text).unwrap_or_else(|| panic!("no {text}"));
        window.runner.click_cursor(place);
        settle(window);
    }

    pub fn press(window: &mut TestWindow, key: NamedKey) {
        window.runner.press_key(Key::Named(key));
        settle(window);
    }

    pub fn drag(window: &mut TestWindow, from: (f64, f64), by: (f64, f64)) {
        window.runner.move_cursor(from);
        window.runner.press_cursor(from);
        let at = |step: i32| {
            let part = f64::from(step) / 10.0;
            (from.0 + by.0 * part, from.1 + by.1 * part)
        };
        for step in 1..=10 {
            window.runner.move_cursor(at(step));
            window.runner.poll(FRAME, FRAME);
        }
        window.runner.release_cursor(at(10));
        settle(window);
    }
}

#[cfg(test)]
mod tests {
    use super::driver::{click, drag, label, open, press};
    use super::*;

    #[test]
    fn a_drag_opens_the_sidebar_only_from_its_edge() {
        assert_eq!(dragged(false, true, 10.0, 60.0, 380.0), Some(true));
        assert_eq!(dragged(false, true, 30.0, 60.0, 380.0), None);
        assert_eq!(dragged(false, true, 10.0, 30.0, 380.0), None);
        assert_eq!(dragged(false, false, 370.0, -60.0, 380.0), Some(true));
        assert_eq!(dragged(true, true, 200.0, -60.0, 380.0), Some(false));
        assert_eq!(dragged(true, false, 200.0, -60.0, 380.0), None);
    }

    #[test]
    fn a_narrow_window_floats_the_sidebar() {
        let mut window = open(|| OverlaySplitDemo.into_element(), 380.0);
        assert!(label(&window, "Sidebar").is_none());
        drag(&mut window, (10.0, 300.0), (100.0, 0.0));
        assert!(label(&window, "Sidebar").is_some());
        click(&mut window, "End");
        assert!(label(&window, "Sidebar").is_some_and(|(x, _)| x > 190.0));
        press(&mut window, NamedKey::Escape);
        assert!(label(&window, "Sidebar").is_none());
    }

    #[test]
    fn a_narrow_window_stacks_the_content_over_the_sidebar() {
        let mut window = open(|| NavigationSplitDemo.into_element(), 380.0);
        click(&mut window, "Open Content");
        assert!(label(&window, "Sidebar").is_none());
        press(&mut window, NamedKey::Escape);
        assert!(label(&window, "Sidebar").is_some());
    }
}

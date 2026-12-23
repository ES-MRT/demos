use bk::app::{Shortcut, ShortcutKey};
use bk::interaction::use_interaction;
use bk::prelude::*;
use torin::prelude::{Content, Position};

use super::split_views::{Unavailable, cover, under_bar};
use crate::layout::{StatusPage, run_demo_button};
use crate::page::{DemoWindow, Page};
use crate::symbols::SystemImage;

/// Opens the demo of a switcher in the toolbar that moves to the bottom of a narrow window.
#[derive(PartialEq)]
pub struct ViewSwitcherPage;

impl Component for ViewSwitcherPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(
            Page::ViewSwitcher,
            "SegmentedControl, ToolbarItem, Shortcut",
        )
        .note(
            "The kit's segmented control shows no icon next to a label, so the switcher draws both and a \
            badge on top of it. The kit has no tab bar at the bottom of a window, so the one for narrow \
            windows is made of buttons. Command-1 to Command-4 pick a view.",
        )
        .child(run_demo_button("Run the Demo", move |_| {
            open.open_value(DemoWindow::ViewSwitcher)
        }))
    }
}

struct ClockView {
    title: &'static str,
    symbol: &'static str,
    badge: u32,
    summary: &'static str,
}

const VIEWS: [ClockView; 4] = [
    ClockView {
        title: "World",
        symbol: "globe",
        badge: 0,
        summary: "See what time it is in other cities.",
    },
    ClockView {
        title: "Alarm",
        symbol: "alarm",
        badge: 0,
        summary: "Get a sound at a time you set.",
    },
    ClockView {
        title: "Stopwatch",
        symbol: "stopwatch",
        badge: 3,
        summary: "Measure how long something takes. Three laps are new.",
    },
    ClockView {
        title: "Timer",
        symbol: "timer",
        badge: 0,
        summary: "Count down to zero from a length you choose.",
    },
];

/// Four views of a clock and the switcher between them.
#[derive(PartialEq)]
pub struct ViewSwitcherDemo;

impl Component for ViewSwitcherDemo {
    fn render(&self) -> impl IntoElement {
        let mut selection = use_state(|| 0usize);
        let mut width = use_state(|| f32::INFINITY);
        let is_compact = *width.read() <= 550.0;
        let view = &VIEWS[*selection.read()];
        let bar = Titlebar::new()
            .title("View Switcher Demo")
            .shows_title(is_compact)
            .hairline(true);
        let bar = if is_compact {
            bar
        } else {
            bar.toolbar(ToolbarItem::new(
                ToolbarItemPlacement::Principal,
                Switcher { selection },
            ))
        };
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if let Some(index) = picked(event.modifiers, &event.key) {
                    selection.set_if_modified(index);
                }
            })
            .child(under_bar(
                bar,
                rect()
                    .expanded()
                    .content(Content::Flex)
                    .child(
                        rect().width(Size::fill()).height(Size::flex(1.0)).child(
                            Unavailable::new(view.title, view.symbol).description(view.summary),
                        ),
                    )
                    .maybe_child(is_compact.then_some(BottomBar { selection })),
            ))
    }
}

/// The view that Command and its number pick.
fn picked(modifiers: Modifiers, key: &Key) -> Option<usize> {
    (0..VIEWS.len()).find(|index| {
        // The kit reads Command as Ctrl, which it is on Linux.
        Shortcut::ctrl(ShortcutKey::Char((b'1' + *index as u8) as char)).matches(modifiers, key)
    })
}

/// The kit's segments without their text, with an icon, a label and a badge over each.
#[derive(PartialEq)]
struct Switcher {
    selection: State<usize>,
}

impl Component for Switcher {
    fn render(&self) -> impl IntoElement {
        let palette = Palette::current();
        let is_active = palette.accent == Palette::system().accent;
        let ink = if is_active {
            palette.label
        } else {
            palette.tertiary_label
        };
        let control = VIEWS.iter().fold(
            SegmentedControl::new("View", self.selection).style(move |style| {
                let clear = StateValue::new(ShapeStyle::Clear);
                SegmentedControlStyle {
                    equal_segments: true,
                    segment_padding_x: 20.1,
                    padding: 4.0,
                    gap: 0.0,
                    segment_height: 28.0,
                    shape: Shape::Capsule,
                    segment_shape: Shape::Capsule,
                    divider: clear.clone(),
                    label: clear.clone(),
                    selected_label: clear,
                    selected: StateValue::new(ShapeStyle::Color(Rgba {
                        a: 0.08,
                        ..palette.label
                    })),
                    ..style
                }
            }),
            |control, view| control.segment(view.title),
        );
        let cells = VIEWS.iter().map(|view| {
            rect()
                .width(Size::flex(1.0))
                .height(Size::fill())
                .direction(Direction::Horizontal)
                .center()
                .spacing(3.0)
                .child(
                    SystemImage::new(view.symbol)
                        .image_scale(ImageScale::Large)
                        .color(ink)
                        .centered(),
                )
                .child(Text::new(view.title).font(BODY).color(color(ink)))
                .maybe_child(badge(view.badge, 1.0, -6.0))
                .into_element()
        });
        rect()
            .width(Size::px(430.0))
            .height(Size::px(36.0))
            .child(control)
            .child(
                cover()
                    .padding((0.0, 4.0))
                    .direction(Direction::Horizontal)
                    .content(Content::Flex)
                    .interactive(false)
                    .accessibility_hidden(true)
                    .children(cells),
            )
    }
}

/// How many things are new, at the top right of a view with this much room.
fn badge(count: u32, top: f32, right: f32) -> Option<Rect> {
    (count > 0).then(|| {
        rect()
            .position(Position::new_absolute().top(top).right(right))
            .height(Size::px(13.0))
            .padding((0.0, 5.0))
            .corner_radius(6.5)
            .center()
            // The tint stays in an inactive window, as in SwiftUI.
            .background(color(Palette::system().accent))
            .child(
                Text::new(count.to_string())
                    .font(CAPTION_2)
                    .bold(true)
                    .color(Color::WHITE),
            )
    })
}

#[derive(PartialEq)]
struct BottomBar {
    selection: State<usize>,
}

impl Component for BottomBar {
    fn render(&self) -> impl IntoElement {
        rect()
            .width(Size::fill())
            .direction(Direction::Horizontal)
            .content(Content::Flex)
            .a11y_role(AccessibilityRole::TabList)
            .a11y_alt("View")
            .children((0..VIEWS.len()).map(|index| {
                rect()
                    .width(Size::flex(1.0))
                    .child(BottomTab {
                        index,
                        selection: self.selection,
                    })
                    .into_element()
            }))
    }
}

#[derive(PartialEq)]
struct BottomTab {
    index: usize,
    selection: State<usize>,
}

impl Component for BottomTab {
    fn render(&self) -> impl IntoElement {
        let (index, mut selection) = (self.index, self.selection);
        let view = &VIEWS[index];
        let interaction = use_interaction();
        let is_selected = *selection.read() == index;
        let ink = if is_selected {
            Palette::system().accent
        } else {
            Palette::current().secondary_label
        };
        interaction.inner_focus_ring(
            interaction
                .attach(rect(), true)
                .a11y_role(AccessibilityRole::Tab)
                .a11y_alt(view.title)
                .a11y_builder(move |node| {
                    node.set_selected(is_selected);
                    if view.badge > 0 {
                        node.set_value(format!("{} new", view.badge));
                    }
                })
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .padding((8.0, 0.0))
                .spacing(3.0)
                .on_press(move |_| selection.set_if_modified(index))
                .child(
                    rect()
                        .width(Size::px(20.0))
                        .cross_align(Alignment::Center)
                        .child(
                            SystemImage::new(view.symbol)
                                .font(TITLE_2.size as f32)
                                .color(ink),
                        )
                        .maybe_child(badge(view.badge, -5.0, -12.0)),
                )
                .child(
                    Text::new(view.title)
                        .font(Font {
                            weight: 400,
                            ..CAPTION
                        })
                        .color(color(ink)),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, label, open};

    #[test]
    fn command_and_a_number_pick_a_view() {
        let key = |text: &str| Key::Character(text.into());
        assert_eq!(picked(Modifiers::CONTROL, &key("1")), Some(0));
        assert_eq!(picked(Modifiers::CONTROL, &key("4")), Some(3));
        assert_eq!(picked(Modifiers::CONTROL, &key("5")), None);
        assert_eq!(picked(Modifiers::empty(), &key("1")), None);
    }

    #[test]
    fn a_narrow_window_switches_at_the_bottom() {
        let mut window = open(|| ViewSwitcherDemo.into_element(), 400.0);
        click(&mut window, "Timer");
        assert!(label(&window, VIEWS[3].summary).is_some());
    }
}

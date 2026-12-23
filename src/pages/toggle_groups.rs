use bk::prelude::*;
use torin::prelude::Position;

use crate::controls::{card, control_row, lifted_row};
use crate::layout::form_page;
use crate::page::Page;

pub type Item = (&'static str, &'static str);

const VIEWS: &[Item] = &[
    ("Grid View", "square.grid.2x2"),
    ("List View", "list.bullet"),
    ("Dual View", "rectangle.split.2x1"),
];
const ALIGNMENTS: &[Item] = &[
    ("Left Align", "text.alignleft"),
    ("Center Align", "text.aligncenter"),
    ("Right Align", "text.alignright"),
    ("Justify", "text.justify"),
];
const MODES: &[Item] = &[("Picture Mode", "camera"), ("Recording Mode", "video")];

#[derive(PartialEq)]
pub struct ToggleGroupsPage;

impl Component for ToggleGroupsPage {
    fn render(&self) -> impl IntoElement {
        let clock = use_state(|| 0);
        let view = use_state(|| 0);
        let alignment = use_state(|| 0);
        let mode = use_state(|| 0);
        form_page(
            Page::ToggleGroups,
            "SegmentedControl, Button, ButtonStyle::borderless",
            Some(
                "A segmented control always has a background. The flat group is a row of toggle buttons in the borderless style, kept to one choice here.",
            ),
            [Section::new().illustration(card([
                control_row(
                    "Group with Labels",
                    SegmentedControl::new("Group with Labels", clock)
                        .segment("24-hour")
                        .segment("AM / PM")
                        .style(|style| SegmentedControlStyle {
                            equal_segments: true,
                            ..style
                        }),
                ),
                control_row(
                    "Group with Icons",
                    IconPicker {
                        title: "Group with Icons",
                        selection: view,
                        items: VIEWS,
                        segment_width: 29.0,
                        is_round: false,
                    },
                ),
                lifted_row(
                    "Flat Group",
                    -2.0,
                    FlatPicker {
                        selection: alignment,
                        items: ALIGNMENTS,
                    },
                ),
                control_row(
                    "Round Group",
                    IconPicker {
                        title: "Round Group",
                        selection: mode,
                        items: MODES,
                        segment_width: 30.0,
                        is_round: true,
                    },
                ),
            ]))],
        )
    }
}

/// A segmented control of system symbols. The kit's takes only its own, so these lie over the segments.
#[derive(PartialEq)]
pub struct IconPicker {
    pub title: &'static str,
    pub selection: State<usize>,
    pub items: &'static [Item],
    pub segment_width: f32,
    pub is_round: bool,
}

impl Component for IconPicker {
    fn render(&self) -> impl IntoElement {
        let (width, is_round) = (self.segment_width, self.is_round);
        let mut selection = self.selection;
        let palette = Palette::current();
        let segments = self.items.iter().fold(
            SegmentedControl::new(self.title, selection),
            |control, (name, _)| control.segment(*name),
        );
        let segments = segments.style(move |style| {
            let (shape, segment_shape) = match is_round {
                true => (Shape::Capsule, Shape::Capsule),
                false => (style.shape, style.segment_shape),
            };
            SegmentedControlStyle {
                // The names are only for accessibility: no ink, and no room in a segment.
                font: Font {
                    size: 0,
                    ..style.font
                },
                segment_padding_x: width / 2.0,
                label: StateValue::new(ShapeStyle::Clear),
                selected_label: StateValue::new(ShapeStyle::Clear),
                shape,
                segment_shape,
                ..style
            }
        });
        let icons = self
            .items
            .iter()
            .enumerate()
            .map(|(index, (name, symbol))| {
                let ink = if index == *selection.read() {
                    palette.on_accent
                } else {
                    palette.label
                };
                rect()
                    .width(Size::px(width))
                    .height(Size::px(24.0))
                    .center()
                    .on_press(move |_| selection.set_if_modified(index))
                    .help(*name)
                    .child(
                        Image::system(Symbol::Named(symbol))
                            .color(ink)
                            .cap_centered(),
                    )
            });
        rect().child(segments).child(
            rect()
                .position(Position::new_absolute().top(0.0).left(0.0))
                .direction(Direction::Horizontal)
                .children(icons),
        )
    }
}

/// Toggle buttons in SwiftUI's accessory bar style, one of them on. The left and right arrows move the choice.
#[derive(PartialEq)]
struct FlatPicker {
    selection: State<usize>,
    items: &'static [Item],
}

impl Component for FlatPicker {
    fn render(&self) -> impl IntoElement {
        let mut selection = self.selection;
        let last = self.items.len() - 1;
        let palette = Palette::current();
        HStack::new()
            .spacing(2.0)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt("Flat Group")
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let chosen = *selection.peek();
                match event.key {
                    Key::Named(NamedKey::ArrowLeft) if chosen > 0 => selection.set(chosen - 1),
                    Key::Named(NamedKey::ArrowRight) if chosen < last => selection.set(chosen + 1),
                    _ => {}
                }
            })
            .children(
                self.items
                    .iter()
                    .enumerate()
                    .map(|(index, (name, symbol))| {
                        let is_on = index == *selection.read();
                        let ink = if is_on {
                            palette.label
                        } else {
                            palette.secondary_label
                        };
                        Button::new(*name)
                            .label(move || Image::system(Symbol::Named(symbol)).color(ink))
                            .style(ButtonStyle::borderless)
                            .style(move |style| ButtonStyle {
                                height: 21.0,
                                padding_x: 12.0,
                                background: if is_on {
                                    StateValue::new(ShapeStyle::Color(Rgba {
                                        a: palette.label.a * 0.15,
                                        ..palette.label
                                    }))
                                } else {
                                    style.background
                                },
                                ..style
                            })
                            .a11y_builder(move |node| node.set_toggled(is_on.into()))
                            .on_press(move |_| selection.set_if_modified(index))
                            .help(*name)
                    }),
            )
    }
}

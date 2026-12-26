use bk::canvas::{Canvas, CanvasContext};
use bk::interaction::use_interaction;
use bk::menu::{MenuItem, pop_up};
use bk::prelude::*;
use bk::views::group::GroupBox;
use ctdesign::{SYSTEM_COLORS, SYSTEM_COLORS_DARK, UTILITY_TITLE};
use skia_safe::{Data, FilterMode, Image as SkImage, MipmapMode, Paint, SamplingOptions};
use torin::prelude::{Area, Content, Position};

use super::split_views::{cover, under_bar};
use super::style_windows::is_development;
use super::toggle_groups::IconPicker;
use crate::layout::{FirstControl, StatusPage, run_demo_button, use_first_focus};
use crate::page::{DemoWindow, Page};

/// Opens the demo of the styles that the kit's elements take.
#[derive(PartialEq)]
pub struct StyleClassesPage;

impl Component for StyleClassesPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(
            Page::StyleClasses,
            "ButtonStyle, Font, StateValue, Glass, Shape, Form",
        )
        .note(
            "The kit has no class names for styles. Elements take a style closure and modifiers instead, and \
            each sample shows its code when you point at it. Joined fields, round check marks and cards you can \
            click are not elements of the kit, so they are built here from its parts.",
        )
        .child(run_demo_button("Run the Demo", move |_| {
            open.open_value(DemoWindow::StyleClasses)
        }))
    }
}

/// The widest window with the narrow layout.
const NARROW: f32 = 550.0;
/// Samples of every style in one grouped form.
#[derive(PartialEq)]
pub struct StyleClassesDemo;

impl Component for StyleClassesDemo {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let shows_progress = use_state(|| false);
        let wants_focus = use_first_focus();
        let open = use_open_window();
        let is_narrow = *width.read() <= NARROW;
        let mut scrolled_width = use_state(|| 0.0f32);
        let margin = ((*width.read() - 680.0) / 2.0).max(20.0);
        // A scroller that is always shown takes its room from the margin, not from the form.
        let trailing = (margin - (*width.read() - *scrolled_width.read())).max(0.0);
        let form = [
            Section::new().child(
                Text::new("Point at a sample to see the code that gives it its look.")
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
            ),
            sample_section(
                "Buttons",
                "Style, shape, size and role combine freely. Add a tint for a colour of your own.",
                [button_grid(is_narrow, wants_focus), ButtonShapes.into_element()],
            ),
            sample_section(
                "Text Fields",
                "Colour the text and the border to show the state of a value.",
                [Fields { is_narrow }.into_element()],
            ),
            sample_section(
                "Toggle Groups",
                "A segmented picker, or toggles that look like buttons.",
                [ToggleGroupSamples { is_narrow }.into_element()],
            ),
            sample_section(
                "Linked Controls",
                "Controls that belong together share one shape. Fields do so with the plain style and a background.",
                [LinkedRow.into_element(), LinkedColumns.into_element()],
            ),
            sample_section(
                "Labels",
                "Text styles set the size and weight. Semantic colours follow the appearance.",
                [labels(is_narrow)],
            ),
            sample_section(
                "Cards and Boxed Lists",
                "A group box holds related content. A section of a grouped form is a boxed list.",
                [cards()],
            ),
            Section::new().children([
                rect()
                    .width(Size::fill())
                    .help("Form, Section")
                    .child(Text::new("Row"))
                    .into_element(),
                Highlight::row(
                    "Row (Activatable)",
                    Text::new("Row (Activatable)").into_element(),
                    |()| {},
                )
                .help("Form, a row with use_interaction()")
                .into_element(),
            ]),
            sample_section(
                "App Icons",
                "A soft shadow lifts an icon off the page. At 32 points and below, macOS picks the small drawing and needs no shadow.",
                [icons()],
            ),
            sample_section(
                "Check Boxes",
                "Large round check marks suit picking items, as in a photo library.",
                [CheckSamples.into_element()],
            ),
            sample_section(
                "Toolbars",
                "Accessory bar buttons stay flat until you point at them. Glass suits controls that float over media. The bordered style gives a button its normal look back.",
                [accessory_bar(), MediaBar.into_element()],
            ),
            sample_section(
                "Backgrounds",
                "Any view can take these backgrounds, and its text follows.",
                [Backgrounds.into_element()],
            ),
            Section::titled("Miscellaneous").children(miscellaneous(shows_progress, open)),
        ]
        .into_iter()
        .fold(Form::new(), Form::section)
        .style(move |style| FormStyle {
            padding: [style.padding[0], trailing, style.padding[2], margin],
            // SwiftUI leaves more room over a section's title than the kit.
            header_padding: [
                style.header_padding[0] + 20.0,
                style.header_padding[1],
                style.header_padding[2],
                style.header_padding[3],
            ],
            ..style
        });
        under_bar(
            Titlebar::new().title("Style Classes").hairline(true),
            rect()
                .expanded()
                .on_sized(move |event: Event<SizedEventData>| {
                    width.set_if_modified(event.area.width())
                })
                .maybe_child((*width.read() > 0.0).then(|| ScrollView::new().expanded().child(
                    rect()
                        .width(Size::fill())
                        .on_sized(move |event: Event<SizedEventData>| {
                            scrolled_width.set_if_modified(event.area.width())
                        })
                        .child(form),
                )))
                .maybe_child(shows_progress.read().then(|| {
                    rect()
                        .position(Position::new_absolute().top(0.0).left(0.0))
                        .layer(Layer::Overlay)
                        .width(Size::percent(100.0))
                        .help(".position(Position::new_absolute()).child(ProgressView::determinate(..))")
                        .child(ProgressView::determinate("Sample progress", 0.5).control_size(ControlSize::Small))
                })),
        )
    }
}

/// A section with a title and a line about it.
fn sample_section(
    title: &'static str,
    summary: &'static str,
    rows: impl IntoIterator<Item = Element>,
) -> Section {
    Section::new()
        .header(
            VStack::new()
                .width(Size::fill())
                .cross_align(Alignment::Start)
                .spacing(2.0)
                .child(Text::new(title).font(HEADLINE))
                .child(secondary(summary, UTILITY_TITLE)),
        )
        .children(rows)
}

fn secondary(text: &'static str, font: Font) -> Text {
    Text::new(text)
        .font(font)
        .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
}

/// SwiftUI's `LazyVGrid` with this many flexible columns.
fn grid(columns: usize, spacing: f32, items: Vec<Element>) -> Element {
    rect()
        .width(Size::fill())
        .spacing(spacing)
        .children(
            items
                .chunks(columns)
                .map(|row| columns_of(spacing, row.iter().cloned())),
        )
        .into_element()
}

/// Views side by side that share the width.
fn columns_of(spacing: f32, items: impl IntoIterator<Item = Element>) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Start)
        .spacing(spacing)
        .children(
            items
                .into_iter()
                .map(|item| rect().width(Size::flex(1.0)).child(item)),
        )
        .into_element()
}

/// Side by side, or below each other in a narrow window.
fn adaptive(is_narrow: bool, spacing: f32, items: Vec<Element>) -> Element {
    match is_narrow {
        true => grid(1, 12.0, items),
        false => columns_of(spacing, items),
    }
}

pub fn system(tint: SystemColor) -> Rgba {
    let colors = match bk::theme::resolved().scheme.is_dark() {
        true => SYSTEM_COLORS_DARK,
        false => SYSTEM_COLORS,
    };
    colors[tint as usize]
}

/// Stands in for the picture or video under floating controls. Its views take the colours of the dark look.
fn media(content: impl IntoElement) -> Element {
    let ink = |a: f32| Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a,
    };
    let system = Palette::system();
    let palette = Palette {
        label: ink(0.85),
        secondary_label: ink(0.55),
        tertiary_label: ink(0.25),
        control_background: ink(0.15),
        system_fill: ink(0.25),
        separator: ink(0.1),
        segment_divider: ink(0.15),
        accent_inactive: ink(0.25),
        ..system
    };
    let stops =
        [SystemColor::Indigo, SystemColor::Teal].map(|tint| SYSTEM_COLORS_DARK[tint as usize]);
    rect()
        .padding(10.0)
        .corner_radius(12.0)
        .background_style(ShapeStyle::Gradient(Gradient::new(
            270.0,
            vec![
                (ShapeStyle::Color(stops[0]), 0.0),
                (ShapeStyle::Color(stops[1]), 1.0),
            ],
        )))
        .child(content.environment(palette))
        .into_element()
}

/// SwiftUI's `.glassEffect()` in the dark look.
// shortcut: the kit's glass follows the look of the window and does not go over a view's own pixels, so this is a plain shade; use
// `glass_effect` when the kit gives it a look of its own.
fn dark_glass(radius: f32) -> Rect {
    rect()
        .corner_radius(radius)
        .background(Color::from_af32rgb(0.45, 0, 0, 0))
        .border(
            Border::new()
                .width(1.0)
                .alignment(BorderAlignment::Inner)
                .fill(Color::from_af32rgb(0.3, 0, 0, 0)),
        )
}

// Buttons

fn button_grid(is_narrow: bool, wants_focus: State<bool>) -> Element {
    let is_active = crate::layout::is_window_active();
    let button = |title| Button::new(title).width(Size::fill());
    let prominent = move |fill: ShapeStyle| {
        move |style: ButtonStyle| match is_active {
            true => ButtonStyle {
                background: StateValue::new(fill.clone()),
                ..style.bordered_prominent()
            },
            // A prominent button of an inactive window looks like any other, as in AppKit.
            false => style,
        }
    };
    grid(
        if is_narrow { 2 } else { 4 },
        6.0,
        vec![
            FirstControl {
                wants_focus,
                control: button("Regular").into_element(),
            }
            .into_element(),
            rect()
                .width(Size::fill())
                .help(".style(ButtonStyle::borderless)")
                .child(button("Flat").style(move |style| ButtonStyle {
                    label: StateValue::new(ShapeStyle::Role(Role::SecondaryLabel)),
                    ..style.borderless()
                }))
                .into_element(),
            rect()
                .width(Size::fill())
                .help(".style(ButtonStyle::bordered_prominent)")
                .child(button("Suggested").style(prominent(ShapeStyle::Accent)))
                .into_element(),
            rect()
                .width(Size::fill())
                .help("ButtonStyle { background: SystemColor::Red, ..style.bordered_prominent() }")
                .child(button("Destructive").style(prominent(ShapeStyle::System(SystemColor::Red))))
                .into_element(),
        ],
    )
}

#[derive(PartialEq)]
struct ButtonShapes;

impl Component for ButtonShapes {
    fn render(&self) -> impl IntoElement {
        let circle = |button: Button| {
            button.size(ControlSize::Large).style(|style| ButtonStyle {
                shape: Shape::Circle,
                ..style
            })
        };
        HStack::new()
            .width(Size::fill())
            .main_align(Alignment::Center)
            .cross_align(Alignment::Center)
            .spacing(24.0)
            .child(
                HStack::new()
                    .spacing(6.0)
                    .help("Shape::Circle")
                    .child(circle(
                        Button::new("Add")
                            .label(|| Image::system(Symbol::Named("plus")).cap_centered()),
                    ))
                    .child(circle(Button::new("A"))),
            )
            .child(
                rect().help("Shape::Capsule").child(
                    Button::new("Pill Button")
                        .size(ControlSize::Large)
                        .style(|style| ButtonStyle {
                            shape: Shape::Capsule,
                            ..style
                        }),
                ),
            )
            .child(media(
                HStack::new()
                    .spacing(4.0)
                    .margin((1.0, -1.0))
                    .help("ButtonStyle::glass")
                    .child(GlassButton("Previous", "chevron.backward"))
                    .child(GlassButton("Next", "chevron.forward")),
            ))
    }
}

/// A round glass button over media.
#[derive(PartialEq)]
struct GlassButton(&'static str, &'static str);

impl Component for GlassButton {
    fn render(&self) -> impl IntoElement {
        let symbol = self.1;
        let ink = media_ink();
        dark_glass(12.0).child(
            Button::new(self.0)
                .label(move || {
                    Image::system(Symbol::Named(symbol))
                        .color(ink)
                        .cap_centered()
                })
                .style(|style| ButtonStyle {
                    height: 24.0,
                    padding_x: 0.0,
                    shape: Shape::Circle,
                    ..style.borderless()
                }),
        )
    }
}

/// The ink of a symbol on glass: AppKit dims it in an inactive window.
fn media_ink() -> Rgba {
    let palette = Palette::current();
    match crate::layout::is_window_active() {
        true => palette.label,
        false => palette.secondary_label,
    }
}

// Text fields

/// Keeps the texts, since each field changes its place with the width.
#[derive(PartialEq)]
struct Fields {
    is_narrow: bool,
}

impl Component for Fields {
    fn render(&self) -> impl IntoElement {
        let fields = [
            ("Regular", None, "TextField"),
            (
                "Success",
                Some(SystemColor::Green),
                "TextFieldStyle { text, border: SystemColor::Green }",
            ),
            (
                "Warning",
                Some(SystemColor::Orange),
                "TextFieldStyle { text, border: SystemColor::Orange }",
            ),
            (
                "Error",
                Some(SystemColor::Red),
                "TextFieldStyle { text, border: SystemColor::Red }",
            ),
        ]
        .map(|(name, tint, code)| {
            SampleField {
                name,
                text: use_state(|| name.to_owned()),
                tint,
                code,
            }
            .into_element()
        });
        grid(if self.is_narrow { 1 } else { 2 }, 12.0, fields.into())
    }
}

#[derive(PartialEq)]
struct SampleField {
    name: &'static str,
    text: State<String>,
    tint: Option<SystemColor>,
    code: &'static str,
}

impl Component for SampleField {
    fn render(&self) -> impl IntoElement {
        let tint = self.tint;
        let ink = tint.map_or_else(|| Palette::current().label, system);
        HStack::new()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(6.0)
            .help(self.code)
            .child(
                rect()
                    .width(Size::flex(1.0))
                    .child(TextField::new(self.text, self.name).style(move |style| {
                        match tint {
                            Some(tint) => TextFieldStyle {
                                text: StateValue::new(ShapeStyle::System(tint)),
                                border: StateValue::new(ShapeStyle::System(tint))
                                    .focused(ShapeStyle::Accent),
                                ..style
                            },
                            None => style,
                        }
                    })),
            )
            .child(Image::system(Symbol::Named("doc.on.doc")).color(ink))
    }
}

// Toggle groups

#[derive(PartialEq)]
struct ToggleGroupSamples {
    is_narrow: bool,
}

impl Component for ToggleGroupSamples {
    fn render(&self) -> impl IntoElement {
        let mut flat = use_state(|| 0usize);
        let round = use_state(|| 0usize);
        let floating = use_state(|| 0usize);
        let sample = |title: &'static str, content: Element| {
            rect()
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .spacing(6.0)
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::px(48.0))
                        .center()
                        .child(content),
                )
                .child(secondary(title, FOOTNOTE))
                .into_element()
        };
        let toggles = HStack::new()
            .spacing(4.0)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt("Flat")
            .help(".style(ButtonStyle::borderless).toggled(true)")
            .children(
                ["List", "Grid"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, title)| {
                        // One of the group is always on, so turning the active one off does nothing.
                        let is_on = index == *flat.read();
                        Button::new(title)
                            .style(move |style| accessory(style, is_on))
                            .style(move |style| ButtonStyle {
                                height: 28.0,
                                padding_x: 14.0,
                                shape: Shape::Capsule,
                                label: match is_on {
                                    true => style.label,
                                    false => {
                                        StateValue::new(ShapeStyle::Role(Role::SecondaryLabel))
                                    }
                                },
                                ..style
                            })
                            .a11y_builder(move |node| node.set_toggled(is_on.into()))
                            .on_press(move |_| flat.set_if_modified(index))
                    }),
            );
        adaptive(
            self.is_narrow,
            12.0,
            vec![
                sample("Flat", toggles.into_element()),
                sample(
                    "Round",
                    rect()
                        .width(Size::fill())
                        .help("SegmentedControlStyle { shape: Shape::Capsule, ..style }")
                        .child(capsule_picker("Round", round))
                        .into_element(),
                ),
                sample(
                    "Floating",
                    rect()
                        .width(Size::fill())
                        .child(media(Floating(floating)))
                        .into_element(),
                ),
            ],
        )
    }
}

fn capsule_picker(title: &'static str, selection: State<usize>) -> SegmentedControl {
    SegmentedControl::new(title, selection)
        .segment("List")
        .segment("Grid")
        .size(ControlSize::Large)
        .style(|style| SegmentedControlStyle {
            equal_segments: true,
            shape: Shape::Capsule,
            segment_shape: Shape::Capsule,
            ..style
        })
        .width(Size::fill())
}

#[derive(PartialEq)]
struct Floating(State<usize>);

impl Component for Floating {
    fn render(&self) -> impl IntoElement {
        let label = Palette::current().label;
        let is_active = crate::layout::is_window_active();
        dark_glass(14.0)
            .width(Size::fill())
            .help(".glass_effect(Glass::REGULAR, Shape::Capsule)")
            .child(capsule_picker("Floating", self.0).style(move |style| {
                let ink = StateValue::new(ShapeStyle::Color(label));
                SegmentedControlStyle {
                    selected: match is_active {
                        true => style.selected,
                        false => StateValue::new(ShapeStyle::Color(Rgba { a: 0.2, ..label })),
                    },
                    selected_label: ink.clone(),
                    label: ink,
                    ..style
                }
            }))
    }
}

/// SwiftUI's `.buttonStyle(.accessoryBar)`: flat until the pointer is over it, or while it is on.
fn accessory(style: ButtonStyle, is_on: bool) -> ButtonStyle {
    let label = Palette::current().label;
    let fill = |a: f32| {
        ShapeStyle::Color(Rgba {
            a: label.a * a,
            ..label
        })
    };
    let background = StateValue::new(if is_on { fill(0.15) } else { ShapeStyle::Clear })
        .hovered(fill(if is_on { 0.15 } else { 0.08 }))
        .pressed(fill(0.2));
    ButtonStyle {
        background,
        ..style.borderless()
    }
}

// Linked controls

/// The one shape of controls that belong together.
// SwiftUI's `.separator` is half as strong as the kit's.
fn hairline() -> Rgba {
    let separator = Palette::current().separator;
    Rgba {
        a: separator.a * 0.5,
        ..separator
    }
}

fn linked(content: Rect) -> Rect {
    let palette = Palette::current();
    content
        .corner_radius(8.0)
        .overflow(Overflow::Clip)
        .background(color(Rgba {
            a: palette.label.a * 0.06,
            ..palette.label
        }))
        .border(
            Border::new()
                .width(1.0)
                .alignment(BorderAlignment::Inner)
                .fill(color(hairline())),
        )
        .help(".corner_radius(8.0).background(..)")
}

fn linked_field(prompt: &'static str, text: State<String>) -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::px(28.0))
        .padding((6.0, 5.75))
        .child(TextField::new(text, prompt).style(TextFieldStyle::plain))
}

fn line(width: Size, height: Size) -> Rect {
    rect()
        .width(width)
        .height(height)
        .background(color(hairline()))
}

#[derive(PartialEq)]
struct LinkedRow;

impl Component for LinkedRow {
    fn render(&self) -> impl IntoElement {
        const LAYOUTS: &[(&str, &str)] = &[("Grid", "square.grid.2x2"), ("List", "list.bullet")];
        let layout = use_state(|| 0usize);
        let first = use_state(String::new);
        let second = use_state(String::new);
        let ink = Palette::current().secondary_label;
        let divider = || line(Size::px(1.0), Size::px(28.0));
        let entry = |text| {
            rect()
                .width(Size::flex(1.0))
                .child(linked_field("Entry", text))
        };
        HStack::new()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(12.0)
            .child(IconPicker {
                title: "Layout",
                selection: layout,
                items: LAYOUTS,
                segment_width: 27.0,
                is_round: false,
            })
            .child(
                linked(rect())
                    .width(Size::flex(1.0))
                    .height(Size::px(28.0))
                    .direction(Direction::Horizontal)
                    .cross_align(Alignment::Center)
                    .content(Content::Flex)
                    .child(entry(first))
                    .child(divider())
                    .child(entry(second))
                    .child(divider())
                    .child(Button::new("Button").style(move |style| ButtonStyle {
                        height: 28.0,
                        padding_x: 10.0,
                        shape: Shape::Rectangle,
                        label: StateValue::new(ShapeStyle::Color(ink)),
                        ..style.borderless()
                    })),
            )
    }
}

#[derive(PartialEq)]
struct LinkedColumns;

impl Component for LinkedColumns {
    fn render(&self) -> impl IntoElement {
        let ink = Palette::current().secondary_label;
        let icon = |title: &'static str, symbol: &'static str| {
            Button::new(title)
                .label(move || {
                    Image::system(Symbol::Named(symbol))
                        .color(ink)
                        .cap_centered()
                })
                .width(Size::px(36.0))
                .style(|style| ButtonStyle {
                    height: 28.0,
                    padding_x: 0.0,
                    shape: Shape::Rectangle,
                    ..style.borderless()
                })
                .into_element()
        };
        let fields = ["Street", "City", "Province"]
            .map(|prompt| linked_field(prompt, use_state(String::new)).into_element());
        let column = |[first, second, third]: [Element; 3]| {
            let divider = || line(Size::fill(), Size::px(1.0));
            linked(rect())
                .child(first)
                .child(divider())
                .child(second)
                .child(divider())
                .child(third)
        };
        HStack::new()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Start)
            .spacing(12.0)
            .child(
                column([
                    icon("Cut", "scissors"),
                    icon("Copy", "doc.on.doc"),
                    icon("Paste", "doc.on.clipboard"),
                ])
                .width(Size::px(36.0)),
            )
            .child(column(fields).width(Size::flex(1.0)))
    }
}

// Labels

fn labels(is_narrow: bool) -> Element {
    let sample = |code: &'static str, text: Text| rect().help(code).child(text).into_element();
    let tinted =
        |title: &'static str, tint: Rgba, code| sample(code, Text::new(title).color(color(tint)));
    let accent = Palette::system().accent;
    let column = |items: Vec<Element>| {
        VStack::new()
            .width(Size::fill())
            .cross_align(Alignment::Start)
            .spacing(12.0)
            .children(items)
            .into_element()
    };
    let titles = vec![
        sample(
            ".font(LARGE_TITLE).bold(true)",
            Text::new("Title 1").font(LARGE_TITLE).bold(true),
        ),
        sample(
            ".font(TITLE).bold(true)",
            Text::new("Title 2").font(TITLE).bold(true),
        ),
        sample(
            ".font(TITLE_2).bold(true)",
            Text::new("Title 3").font(TITLE_2).bold(true),
        ),
        sample(
            ".font(TITLE_3).bold(true)",
            Text::new("Title 4").font(TITLE_3).bold(true),
        ),
        sample(
            ".font(Font { family: MONO.family, ..BODY })",
            Text::new("Monospace").font(Font {
                family: MONO.family,
                ..BODY
            }),
        ),
        sample(
            ".font_feature((\"tnum\", 1))",
            Text::new("Numeric 0123456789").font_feature(("tnum", 1)),
        ),
        tinted("Accent", accent, ".foreground_style(ShapeStyle::Accent)"),
        tinted(
            "Success",
            system(SystemColor::Green),
            ".foreground_style(ShapeStyle::System(SystemColor::Green))",
        ),
        tinted(
            "Warning",
            system(SystemColor::Orange),
            ".foreground_style(ShapeStyle::System(SystemColor::Orange))",
        ),
        tinted(
            "Error",
            system(SystemColor::Red),
            ".foreground_style(ShapeStyle::System(SystemColor::Red))",
        ),
    ];
    let texts = vec![
        sample(
            ".font(Font { line_pitch: 22, ..TITLE_3 })",
            Text::new("Loose line spacing makes long text, such as an article or a message, easier to read.")
                .font(Font { line_height: 22, line_pitch: 22, ..TITLE_3 }),
        ),
        sample(".font(HEADLINE)", Text::new("Heading").font(HEADLINE)),
        sample(
            ".font(BODY)",
            Text::new("Body is the default style. It suits text that explains a part of the window."),
        ),
        sample(".font(CAPTION).bold(true)", Text::new("Caption Heading").font(FOOTNOTE).bold(true)),
        sample(
            ".font(CAPTION)",
            Text::new("A caption is small. Use it under pictures and for short side notes.").font(FOOTNOTE),
        ),
        sample(
            ".foreground_style(ShapeStyle::Role(Role::SecondaryLabel))",
            secondary("Secondary text steps back, so the main text stands out.", BODY),
        ),
    ];
    let texts = rect()
        .width(Size::fill())
        .max_width(Size::px(220.0))
        .child(column(texts))
        .into_element();
    adaptive(is_narrow, 18.0, vec![column(titles), texts])
}

// Cards and lists

fn cards() -> Element {
    let text = |title: &'static str, height: f32| {
        rect()
            .width(Size::fill())
            .height(Size::px(height))
            .center()
            .child(
                Text::new(title)
                    .width(Size::fill())
                    .text_align(TextAlign::Center),
            )
    };
    let group = move |title| {
        GroupBox::new(None)
            .style(|style| GroupBoxStyle {
                border: None,
                ..style
            })
            .child(text(title, 90.0))
    };
    columns_of(
        12.0,
        [
            rect()
                .width(Size::fill())
                .help("GroupBox")
                .child(group("Card"))
                .into_element(),
            Highlight {
                title: "Card (Activatable)",
                radius: 12.0,
                outset: 0.0,
                content: group("Card (Activatable)").into_element(),
                on_press: Callback::new(|()| {}),
            }
            .help("GroupBox with use_interaction()")
            .into_element(),
            rect()
                .width(Size::fill())
                .help("ButtonStyle { height: 100.0, ..style }")
                .child(
                    Button::new("Card (Button)")
                        .width(Size::fill())
                        .style(|style| ButtonStyle {
                            height: 100.0,
                            ..style
                        }),
                )
                .into_element(),
        ],
    )
}

/// Hover and press feedback for a whole card or row.
#[derive(Clone, PartialEq)]
struct Highlight {
    title: &'static str,
    radius: f32,
    /// How far the feedback reaches past the content.
    outset: f32,
    content: Element,
    on_press: Callback<(), ()>,
}

impl Highlight {
    fn row(title: &'static str, content: Element, on_press: impl Into<Callback<(), ()>>) -> Self {
        Self {
            title,
            radius: 6.0,
            outset: 6.0,
            content,
            on_press: on_press.into(),
        }
    }

    fn help(self, code: &'static str) -> Rect {
        rect().width(Size::fill()).help(code).child(self)
    }
}

impl Component for Highlight {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let on_press = self.on_press.clone();
        let label = Palette::current().label;
        let shade = match (interaction.pressed(), interaction.hovered()) {
            (true, _) => 0.12,
            (false, true) => 0.06,
            (false, false) => 0.0,
        };
        let content = rect()
            .width(Size::fill())
            .margin(-self.outset)
            .padding(self.outset)
            .corner_radius(self.radius)
            .background(color(Rgba {
                a: label.a * shade,
                ..label
            }))
            .child(self.content.clone());
        let button = interaction
            .attach(rect(), true)
            .width(Size::fill())
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(self.title)
            .on_press(move |_| on_press.call(()))
            .child(content);
        interaction.focus_ring(button, self.radius)
    }
}

// App icons

fn icons() -> Element {
    let icon = |size: f32, shadow: f32, code: &'static str| {
        VStack::new()
            .cross_align(Alignment::Center)
            .spacing(6.0)
            .child(rect().help(code).child(AppIcon { size, shadow }))
            .child(secondary(
                match size as u32 {
                    128 => "128",
                    64 => "64",
                    _ => "32",
                },
                FOOTNOTE,
            ))
    };
    HStack::new()
        .width(Size::fill())
        .main_align(Alignment::Center)
        .cross_align(Alignment::End)
        .spacing(24.0)
        .child(icon(128.0, 4.0, "image_filters::drop_shadow(4.0)"))
        .child(icon(64.0, 2.0, "image_filters::drop_shadow(2.0)"))
        .child(icon(32.0, 0.0, "Size::px(32.0)"))
        .into_element()
}

/// The icon of the app with a shadow that follows its outline, which the kit's `shadow` does not.
#[derive(PartialEq)]
struct AppIcon {
    size: f32,
    shadow: f32,
}

impl Component for AppIcon {
    fn render(&self) -> impl IntoElement {
        let (size, shadow) = (self.size, self.shadow);
        let backing = *Platform::get().current_window().scale_factor.read() as f32;
        let image = drawing(
            include_bytes!("../../assets/AppIcon.icns"),
            size,
            size * backing,
        )
        .and_then(|picture| SkImage::from_encoded(Data::new_copy(picture)));
        // The canvas clips, so it leaves room for the shadow.
        let room = shadow * 3.0;
        rect()
            .width(Size::px(size))
            .height(Size::px(size))
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("App icon")
            .maybe_child(image.map(|image| {
                rect()
                    .position(Position::new_absolute().left(-room).top(-room))
                    .width(Size::px(size + 2.0 * room))
                    .height(Size::px(size + 2.0 * room))
                    .child(Canvas::new(
                        u64::from(backing.to_bits()),
                        move |context: &mut CanvasContext| {
                            let mut paint = Paint::default();
                            if shadow > 0.0 {
                                paint.set_image_filter(skia_safe::image_filters::drop_shadow(
                                    (0.0, shadow / 2.0),
                                    (shadow / 2.0, shadow / 2.0),
                                    skia_safe::Color::from_argb(77, 0, 0, 0),
                                    None,
                                    None,
                                    None,
                                ));
                            }
                            context.canvas.draw_image_rect_with_sampling_options(
                                &image,
                                None,
                                skia_safe::Rect::from_xywh(room, room, size, size),
                                SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
                                &paint,
                            );
                        },
                    ))
            }))
    }
}

/// The picture of an `.icns` file for a size in points and in pixels: the small drawings only serve up to 32 points.
fn drawing(file: &[u8], points: f32, pixels: f32) -> Option<&[u8]> {
    const DRAWINGS: [(&[u8; 4], f32, bool); 7] = [
        (b"ic11", 32.0, true),
        (b"ic12", 64.0, true),
        (b"ic07", 128.0, false),
        (b"ic13", 256.0, false),
        (b"ic08", 256.0, false),
        (b"ic09", 512.0, false),
        (b"ic10", 1024.0, false),
    ];
    let mut entries = Vec::new();
    let mut rest = file.get(8..)?;
    while let Some((header, _)) = rest.split_first_chunk::<8>() {
        let (name, length) = header.split_first_chunk::<4>()?;
        let length = u32::from_be_bytes(length.try_into().ok()?) as usize;
        entries.push((*name, rest.get(8..length)?));
        rest = &rest[length..];
    }
    DRAWINGS
        .iter()
        .filter(|(_, side, is_small)| *side >= pixels && *is_small == (points <= 32.0))
        .find_map(|(name, ..)| entries.iter().find(|(entry, _)| entry == *name))
        .map(|(_, picture)| *picture)
}

// Check boxes

#[derive(PartialEq)]
struct CheckSamples;

impl Component for CheckSamples {
    fn render(&self) -> impl IntoElement {
        let regular = [use_state(|| true), use_state(|| false)];
        let selection = [use_state(|| true), use_state(|| false)];
        let pair = |title: &'static str, code: &'static str, boxes: [Element; 2]| {
            let [first, second] = boxes;
            VStack::new()
                .cross_align(Alignment::Center)
                .spacing(6.0)
                .child(
                    HStack::new()
                        .height(Size::px(28.0))
                        .cross_align(Alignment::Center)
                        .spacing(12.0)
                        .help(code)
                        .child(first)
                        .child(second),
                )
                .child(secondary(title, FOOTNOTE))
        };
        let checkbox = |title: &'static str, on| {
            Checkbox::new(title, on)
                .style(|style| CheckboxStyle {
                    label_position: None,
                    ..style
                })
                .into_element()
        };
        HStack::new()
            .width(Size::fill())
            .main_align(Alignment::Center)
            .spacing(48.0)
            .child(pair(
                "Regular",
                "Checkbox",
                [
                    checkbox("Regular, first", regular[0]),
                    checkbox("Regular, second", regular[1]),
                ],
            ))
            .child(pair(
                "Selection Mode",
                "Button with an Image",
                [
                    RoundCheck("Selection Mode, first", selection[0]).into_element(),
                    RoundCheck("Selection Mode, second", selection[1]).into_element(),
                ],
            ))
    }
}

#[derive(PartialEq)]
struct RoundCheck(&'static str, State<bool>);

impl Component for RoundCheck {
    fn render(&self) -> impl IntoElement {
        let mut on = self.1;
        let is_on = *on.read();
        let (symbol, ink) = match is_on {
            true => ("checkmark.circle.fill", Palette::system().accent),
            false => ("circle", Palette::current().secondary_label),
        };
        Button::new(self.0)
            .label(move || {
                Image::system(Symbol::Named(symbol))
                    .font_size(22.0)
                    .color(ink)
            })
            .style(|style| ButtonStyle {
                height: 26.0,
                shape: Shape::Capsule,
                ..style.plain()
            })
            .a11y_role(AccessibilityRole::CheckBox)
            .a11y_builder(move |node| node.set_toggled(is_on.into()))
            .on_press(move |_| on.toggle())
    }
}

// Toolbars

fn accessory_bar() -> Element {
    let button = |title, symbol| AccessoryButton {
        title,
        symbol,
        on_press: Callback::new(|_| {}),
    };
    HStack::new()
        .width(Size::fill())
        .height(Size::px(40.0))
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(6.0)
        .padding((0.0, 8.0))
        .corner_radius(15.0)
        .border(
            Border::new()
                .width(1.0)
                .alignment(BorderAlignment::Inner)
                .fill(color(hairline())),
        )
        .child(OpenMenu)
        .child(button("New Tab", "plus.square.on.square"))
        .child(rect().width(Size::flex(1.0)))
        .child(button("Undo", "arrow.uturn.backward"))
        .child(button("Redo", "arrow.uturn.forward"))
        .child(rect().width(Size::px(12.0)))
        .child(AccessoryButton {
            title: "More",
            symbol: "ellipsis",
            on_press: Callback::new(show_items),
        })
        .into_element()
}

fn show_items(area: Area) {
    let items = (1..=3)
        .map(|item| MenuItem::action(item.to_string(), format!("Item {item}")))
        .collect();
    pop_up(items, area, |_: String| {});
}

/// A flat button of a symbol, whose action gets its place in the window.
#[derive(PartialEq)]
struct AccessoryButton {
    title: &'static str,
    symbol: &'static str,
    on_press: Callback<Area, ()>,
}

impl Component for AccessoryButton {
    fn render(&self) -> impl IntoElement {
        let mut area = use_state(Area::default);
        let (symbol, on_press) = (self.symbol, self.on_press.clone());
        let ink = Palette::current().secondary_label;
        rect()
            .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
            .child(
                Button::new(self.title)
                    .label(move || {
                        Image::system(Symbol::Named(symbol))
                            .color(ink)
                            .cap_centered()
                    })
                    .style(|style| ButtonStyle {
                        height: 21.0,
                        padding_x: 12.0,
                        ..accessory(style, false)
                    })
                    .on_press(move |_| on_press.call(*area.peek())),
            )
    }
}

/// A titled menu button; its arrow only shows under the pointer.
#[derive(PartialEq)]
struct OpenMenu;

impl Component for OpenMenu {
    fn render(&self) -> impl IntoElement {
        let mut area = use_state(Area::default);
        let mut is_hovered = use_state(|| false);
        let ink = match *is_hovered.read() {
            true => Palette::current().secondary_label,
            false => Rgba::TRANSPARENT,
        };
        rect()
            .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
            .on_hover(move |hovered| is_hovered.set_if_modified(hovered))
            .help("ButtonStyle { background: StateValue::new(Clear).hovered(..), ..style }")
            .child(
                Button::new("Open")
                    .label(move || {
                        HStack::new()
                            .width(Size::px(81.0))
                            .content(Content::Flex)
                            .cross_align(Alignment::Center)
                            .padding((0.0, 12.0))
                            .child(rect().width(Size::flex(1.0)).child(Text::new("Open")))
                            .child(
                                Image::system(Symbol::Named("chevron.compact.down"))
                                    .font_size(8.0)
                                    .font_weight(SymbolWeight::Bold)
                                    .color(ink),
                            )
                    })
                    .style(|style| ButtonStyle {
                        height: 21.0,
                        padding_x: 0.0,
                        ..accessory(style, false)
                    })
                    .on_press(move |_| show_items(*area.peek())),
            )
    }
}

/// The controls of a player over its picture.
#[derive(PartialEq)]
struct MediaBar;

impl Component for MediaBar {
    fn render(&self) -> impl IntoElement {
        let position = use_state(|| 50.0f32);
        let volume = use_state(|| 50.0f32);
        let shows_volume = use_state(|| false);
        media(MediaControls {
            position,
            volume,
            shows_volume,
        })
    }
}

#[derive(PartialEq)]
struct MediaControls {
    position: State<f32>,
    volume: State<f32>,
    shows_volume: State<bool>,
}

impl Component for MediaControls {
    fn render(&self) -> impl IntoElement {
        let (position, volume, mut shows_volume) = (self.position, self.volume, self.shows_volume);
        let mut width = use_state(|| 0.0f32);
        let length = *width.read();
        let ink = media_ink();
        let button = |title: &'static str, symbol: &'static str| {
            Button::new(title)
                .label(move || {
                    Image::system(Symbol::Named(symbol))
                        .color(ink)
                        .cap_centered()
                })
                .style(|style| ButtonStyle {
                    height: 21.0,
                    padding_x: 12.0,
                    ..accessory(style, false)
                })
        };
        let loudness = *volume.read();
        dark_glass(20.0)
            .width(Size::fill())
            .height(Size::px(40.0))
            .direction(Direction::Horizontal)
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(8.0)
            .padding((0.0, 8.0))
            .help(".glass_effect(Glass::REGULAR, Shape::Capsule)")
            .child(button("Previous", "backward.end.fill"))
            .child(button("Pause", "pause.fill"))
            .child(button("Next", "forward.end.fill"))
            .child(
                rect()
                    .width(Size::flex(1.0))
                    .on_sized(move |event: Event<SizedEventData>| {
                        width.set_if_modified(event.area.width())
                    })
                    .maybe_child((length > 0.0).then(|| {
                        Slider::new("Position", position)
                            .range(0.0..=100.0)
                            .style(move |style| SliderStyle {
                                width: length,
                                ..style
                            })
                    })),
            )
            .child(
                rect()
                    .popover(shows_volume, (192.0, 48.0), move || {
                        rect()
                            .expanded()
                            .center()
                            .child(Slider::new("Volume", volume).range(0.0..=100.0).style(
                                |style| SliderStyle {
                                    width: 160.0,
                                    ..style
                                },
                            ))
                            .into_element()
                    })
                    .child(
                        button("Volume", volume_symbol(loudness))
                            .a11y_builder(move |node| node.set_value(format!("{loudness:.0}%")))
                            .on_press(move |_| shows_volume.toggle()),
                    ),
            )
    }
}

/// The speaker with as many waves as the volume, from 0 to 100, needs.
fn volume_symbol(volume: f32) -> &'static str {
    match volume {
        ..1.0 => "speaker.slash.fill",
        ..34.0 => "speaker.wave.1.fill",
        ..67.0 => "speaker.wave.2.fill",
        _ => "speaker.wave.3.fill",
    }
}

// Backgrounds

#[derive(PartialEq)]
struct Backgrounds;

impl Component for Backgrounds {
    fn render(&self) -> impl IntoElement {
        let palette = Palette::current();
        // SwiftUI's `.regularMaterial` in the dark look over this form.
        let material = match bk::theme::resolved().scheme.is_dark() {
            true => Color::from_rgb(0x28, 0x28, 0x2a),
            false => Color::from_rgb(0x76, 0x76, 0x77),
        };
        let area = |text: Text, fill: Color, code: &'static str| {
            rect()
                .width(Size::flex(1.0))
                .height(Size::fill())
                .center()
                .background(fill)
                .help(code)
                .child(text)
        };
        rect()
            .width(Size::fill())
            .height(Size::px(100.0))
            .corner_radius(8.0)
            .overflow(Overflow::Clip)
            .direction(Direction::Horizontal)
            .content(Content::Flex)
            .child(area(
                Text::new("Window"),
                color(palette.content_background),
                ".background(palette.window_background)",
            ))
            .child(area(
                Text::new("Content"),
                Color::TRANSPARENT,
                ".background_style(FormStyle::tengen().background)",
            ))
            .child(area(
                Text::new("Floating").color(Color::from_af32rgb(0.85, 255, 255, 255)),
                material,
                "ShapeStyle::Material(Thickness::Regular), .environment(palette)",
            ))
            .child(
                cover().corner_radius(8.0).interactive(false).border(
                    Border::new()
                        .width(1.0)
                        .alignment(BorderAlignment::Inner)
                        .fill(color(hairline())),
                ),
            )
    }
}

// Miscellaneous

fn miscellaneous(shows_progress: State<bool>, open: OpenWindowAction) -> [Element; 4] {
    let other = open.clone();
    [
        window_row("Status Pages", move |()| {
            open.open_value(DemoWindow::StatusPages(next_window()))
        }),
        window_row("Sidebar", move |()| {
            other.open_value(DemoWindow::SidebarStyle(next_window()))
        }),
        switch_row(
            "Development Window",
            "Puts a striped bar under the main window's toolbar, drawn with a Path.",
            is_development(),
        ),
        switch_row(
            "Progress Bar Over Content",
            "Floats a ProgressView over the top edge of this window.",
            shows_progress,
        ),
    ]
}

/// A number of its own for each window, since the kit shows the open one again for a value it has seen.
fn next_window() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static WINDOWS: AtomicU32 = AtomicU32::new(0);
    WINDOWS.fetch_add(1, Ordering::Relaxed)
}

fn window_row(title: &'static str, action: impl Into<Callback<(), ()>>) -> Element {
    let row = HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .child(Text::new(title).width(Size::flex(1.0)))
        .child(
            Image::system(Symbol::Named("chevron.forward"))
                .color(Palette::current().tertiary_label),
        );
    Highlight::row(title, row.into_element(), action).into_element()
}

fn switch_row(title: &'static str, detail: &'static str, on: State<bool>) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Start)
        .spacing(12.0)
        .child(
            VStack::new()
                .width(Size::flex(1.0))
                .cross_align(Alignment::Start)
                .spacing(2.0)
                .child(Text::new(title))
                .child(secondary(detail, UTILITY_TITLE)),
        )
        .child(Switch::new(title, on).size(ControlSize::Mini))
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speaker_follows_the_volume() {
        let symbols = [0.0, 1.0, 34.0, 67.0].map(volume_symbol);
        assert_eq!(
            symbols,
            [
                "speaker.slash.fill",
                "speaker.wave.1.fill",
                "speaker.wave.2.fill",
                "speaker.wave.3.fill"
            ]
        );
    }

    #[test]
    fn an_icon_has_a_drawing_for_every_size() {
        let file = include_bytes!("../../assets/AppIcon.icns");
        let side = |points, pixels| {
            let picture = SkImage::from_encoded(Data::new_copy(drawing(file, points, pixels)?))?;
            Some(picture.width())
        };
        assert_eq!(side(32.0, 32.0), Some(32));
        assert_eq!(side(32.0, 64.0), Some(64));
        // Not the small drawing, though it has as many pixels.
        assert_eq!(side(64.0, 64.0), Some(128));
        assert_eq!(side(128.0, 256.0), Some(256));
        assert_eq!(drawing(b"icns", 32.0, 32.0), None);
    }
}

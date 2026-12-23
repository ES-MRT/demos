use std::time::{Duration, Instant};

use bk::gesture::{DragGesture, DragValue};
use bk::interaction::use_interaction;
use bk::prelude::*;
use torin::prelude::{Content, Position};

use super::bottom_sheet::THROW_MS;
use super::split_views::Unavailable;
use crate::layout::{StatusPage, run_demo_button};
use crate::page::Page;

const PAGES: usize = 3;
/// The strip of the indicators, and the same room on the other side, which keeps the pages centred.
const STRIP: f32 = 32.0;
const SMOOTH: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.0,
};
/// One turn of a mouse wheel sends several events.
const WHEEL_TURN: Duration = Duration::from_millis(300);

/// Pages side by side that stop at each page.
#[derive(PartialEq)]
pub struct CarouselPage;

impl Component for CarouselPage {
    fn render(&self) -> impl IntoElement {
        // The place to be at in pages: 0.5 is halfway between the first and the second.
        let mut place = use_state(|| 0.0f32);
        // Where a drag or a swipe that the pages follow began.
        let mut start = use_state(|| None::<f32>);
        let orientation = use_state(|| 0usize);
        let indicators = use_state(|| 0usize);
        let scroll_wheel = use_state(|| true);
        let long_swipes = use_state(|| false);
        let mut size = use_state(Size2D::default);
        let mut last_turn = use_state(|| None::<Instant>);

        let follows = start.read().is_some();
        let progress = use_animated(
            *place.read(),
            if follows { Animation::None } else { SMOOTH },
        );
        let vertical = *orientation.read() == 1;
        let Size2D { width, height, .. } = *size.read();
        let length = if vertical { height } else { width }.max(1.0);

        let mut follow = move |to: f32| {
            place.set_if_modified(to.clamp(0.0, (PAGES - 1) as f32));
        };
        let mut release = move |thrown: f32| {
            let Some(from) = start() else { return };
            start.set(None);
            place.set(landing(from, thrown, *long_swipes.peek()));
        };
        let page = |index: usize, content: Element| {
            let at = (index as f32 - progress) * length;
            let (left, top) = if vertical { (0.0, at) } else { (at, 0.0) };
            rect()
                .position(Position::new_absolute().left(left).top(top))
                .width(Size::px(width))
                .height(Size::px(height))
                .center()
                .accessibility_hidden(place.read().round() as usize != index)
                .child(content)
        };
        let pages = rect()
            .width(if vertical {
                Size::flex(1.0)
            } else {
                Size::fill()
            })
            .height(if vertical {
                Size::fill()
            } else {
                Size::flex(1.0)
            })
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| size.set_if_modified(event.area.size))
            .gesture(
                DragGesture::new()
                    .minimum_distance(8.0)
                    .on_changed(move |value: DragValue| {
                        if start.peek().is_none() {
                            start.set(Some(progress));
                        }
                        let from = start().unwrap_or(progress);
                        follow(from - along(value.translation, vertical) / length);
                    })
                    .on_ended(move |value: DragValue| {
                        let thrown = along(value.translation, vertical)
                            + along(value.velocity, vertical) * THROW_MS;
                        release(-thrown / length);
                    }),
            )
            .child(
                rect()
                    .expanded()
                    // A drag that ends on a control does not press it.
                    .interactive(!follows)
                    .child(page(0, Introduction.into_element()))
                    .child(page(
                        1,
                        Options {
                            orientation,
                            indicators,
                            scroll_wheel,
                            long_swipes,
                        }
                        .into_element(),
                    ))
                    .child(page(2, LastPage { place }.into_element())),
            );
        rect()
            .expanded()
            .direction(if vertical {
                Direction::Horizontal
            } else {
                Direction::Vertical
            })
            .content(Content::Flex)
            .on_wheel(move |event: Event<WheelEventData>| {
                let delta = (event.delta_x as f32, event.delta_y as f32);
                match (event.source, event.phase) {
                    (WheelSource::Line, _) => {
                        let delta = if delta.1 == 0.0 { delta.0 } else { delta.1 };
                        let rests = last_turn().is_none_or(|turn| turn.elapsed() >= WHEEL_TURN);
                        if *scroll_wheel.peek() && delta != 0.0 && rests {
                            last_turn.set(Some(Instant::now()));
                            let step = if delta < 0.0 { 1.0 } else { -1.0 };
                            follow(place.peek().round() + step);
                        }
                    }
                    (_, TouchPhase::Ended | TouchPhase::Cancelled) => {
                        if let Some(from) = start() {
                            release(*place.peek() - from);
                        }
                    }
                    _ => {
                        if start.peek().is_none() {
                            start.set(Some(progress.round()));
                            place.set(progress);
                        }
                        let from = start().unwrap_or(progress);
                        let to = *place.peek() - along(delta, vertical) / length;
                        follow(if *long_swipes.peek() {
                            to
                        } else {
                            to.clamp(from - 1.0, from + 1.0)
                        });
                    }
                }
            })
            .child(
                rect()
                    .width(Size::px(STRIP))
                    .height(Size::px(STRIP))
                    .interactive(false),
            )
            .child(pages)
            .child(Indicators {
                place,
                progress,
                vertical,
                lines: *indicators.read() == 1,
            })
    }
}

fn along((x, y): (f32, f32), vertical: bool) -> f32 {
    if vertical { y } else { x }
}

/// The page where a swipe from `from` that is heading `thrown` pages on ends.
fn landing(from: f32, thrown: f32, long_swipes: bool) -> f32 {
    let thrown = if long_swipes {
        thrown
    } else {
        thrown.clamp(-1.0, 1.0)
    };
    (from + thrown).round().clamp(0.0, (PAGES - 1) as f32)
}

#[derive(PartialEq)]
struct Indicators {
    place: State<f32>,
    progress: f32,
    vertical: bool,
    lines: bool,
}

impl Component for Indicators {
    fn render(&self) -> impl IntoElement {
        let (mut place, vertical) = (self.place, self.vertical);
        let interaction = use_interaction();
        let mut turn = move |by: f32| {
            let to = (place.peek().round() + by).clamp(0.0, (PAGES - 1) as f32);
            place.set_if_modified(to);
        };
        let label = Palette::current().label;
        let (long, short) = if self.lines { (28.0, 4.0) } else { (8.0, 8.0) };
        let (width, height) = if vertical {
            (short, long)
        } else {
            (long, short)
        };
        let direction = if vertical {
            Direction::Vertical
        } else {
            Direction::Horizontal
        };
        let page = place.read().round() as usize + 1;
        let marks = (0..PAGES).map(|index| {
            let near = (1.0 - (self.progress - index as f32).abs()).max(0.0);
            rect()
                .width(Size::px(width))
                .height(Size::px(height))
                .corner_radius(short / 2.0)
                .background(color(Rgba {
                    a: label.a * (0.25 + 0.65 * near),
                    ..label
                }))
                .into_element()
        });
        let strip = interaction
            .attach(rect(), true)
            .a11y_role(AccessibilityRole::Slider)
            .a11y_alt("Page")
            .a11y_builder(move |node| {
                node.set_value(format!("{page} of {PAGES}"));
                node.add_action(AccessibilityAction::Increment);
                node.add_action(AccessibilityAction::Decrement);
            })
            .on_accessibility_action(
                move |event: Event<AccessibilityActionEventData>| match event.action {
                    AccessibilityAction::Increment => turn(1.0),
                    AccessibilityAction::Decrement => turn(-1.0),
                    _ => {}
                },
            )
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let by = match event.key {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => 1.0,
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => -1.0,
                    _ => return,
                };
                event.stop_propagation();
                event.prevent_default();
                turn(by);
            })
            .direction(direction)
            .cross_align(Alignment::Center)
            .main_align(Alignment::Center)
            .spacing(8.0)
            .padding(6.0)
            .min_width(Size::px(20.0))
            .min_height(Size::px(20.0))
            .children(marks);
        let (width, height) = if vertical {
            (Size::px(STRIP), Size::fill())
        } else {
            (Size::fill(), Size::px(STRIP))
        };
        rect()
            .width(width)
            .height(height)
            .center()
            .child(interaction.focus_ring(strip, 10.0))
    }
}

#[derive(PartialEq)]
struct Introduction;

impl Component for Introduction {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(
            Page::Carousel,
            "DragGesture, WheelEventData, use_animated",
        )
        .note(
            "The kit has no paged view and no page dots. The pages are placed by one animated number \
            that stops at each page; the indicators are drawn here. Turning pages with a swipe, a mouse \
            drag or a wheel is added here too.",
        )
    }
}

#[derive(PartialEq)]
struct Options {
    orientation: State<usize>,
    indicators: State<usize>,
    scroll_wheel: State<bool>,
    long_swipes: State<bool>,
}

impl Component for Options {
    fn render(&self) -> impl IntoElement {
        let mut height = use_state(|| 0.0f32);
        let choice = |title: &'static str, choice: State<usize>, items: [&'static str; 2]| {
            Row::new(title).control(
                items
                    .into_iter()
                    .fold(PopUpButton::new(title, choice), PopUpButton::item),
            )
        };
        let form = Form::new().section(
            Section::new()
                .row(choice(
                    "Orientation",
                    self.orientation,
                    ["Horizontal", "Vertical"],
                ))
                .row(choice(
                    "Page Indicators",
                    self.indicators,
                    ["Dots", "Lines"],
                ))
                .row(Row::toggle("Scroll Wheel", self.scroll_wheel))
                .row(Row::toggle("Long Swipes", self.long_swipes)),
        );
        // The kit's form fills the height it gets and has its own height only in a scroll view, which takes that height here.
        rect()
            .width(Size::fill())
            .max_width(Size::px(440.0))
            .height(Size::px(height.read().max(1.0)))
            .child(
                ScrollView::new().child(
                    rect()
                        .width(Size::fill())
                        .on_sized(move |event: Event<SizedEventData>| {
                            height.set_if_modified(event.area.height())
                        })
                        .child(form.style(|style| FormStyle {
                            padding: [20.0; 4],
                            ..style
                        })),
                ),
            )
    }
}

#[derive(PartialEq)]
struct LastPage {
    place: State<f32>,
}

impl Component for LastPage {
    fn render(&self) -> impl IntoElement {
        let mut place = self.place;
        Unavailable::new("Another Page", "book.pages")
            .description("This is the last one.")
            .actions(run_demo_button("Return to First Page", move |_| {
                place.set(0.0)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, drag, label, open, press};

    #[test]
    fn a_swipe_turns_one_page_unless_long_swipes_are_on() {
        assert_eq!(landing(0.0, 0.4, false), 0.0);
        assert_eq!(landing(0.0, 0.6, false), 1.0);
        assert_eq!(landing(0.0, 2.2, false), 1.0);
        assert_eq!(landing(0.0, 2.2, true), 2.0);
        assert_eq!(landing(2.0, -5.0, true), 0.0);
        assert_eq!(landing(2.0, 1.0, false), 2.0);
    }

    #[test]
    fn a_drag_the_keys_and_the_button_turn_pages() {
        let mut window = open(|| CarouselPage.into_element(), 700.0);
        let shows = |window: &_, text: &str| {
            label(window, text).is_some_and(|(x, _)| (0.0..700.0).contains(&x))
        };
        drag(&mut window, (500.0, 100.0), (-400.0, 0.0));
        assert!(shows(&window, "Orientation"));
        window.runner.click_cursor((350.0, 644.0));
        press(&mut window, NamedKey::ArrowRight);
        assert!(shows(&window, "Another Page"));
        press(&mut window, NamedKey::ArrowUp);
        assert!(shows(&window, "Orientation"));
        // A drag that starts and ends on a control does not press it.
        let row = label(&window, "Horizontal").unwrap();
        drag(&mut window, row, (-400.0, 0.0));
        click(&mut window, "Return to First Page");
        assert!(shows(&window, "Carousel"));
    }
}

use bk::canvas::{AnimatedCanvas, use_drawing};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::platform::Timers;
use bk::prelude::*;
use skia_safe::Point;

use super::liquid_swipe_scene::{LiquidSwipeScene, PLACES, Side, TURN};
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;
use crate::stage_drag::Press;

pub const STUDY: Study = Study {
    page: Page::LiquidSwipe,
    elements: "Stage, Skia paths filled with pictures, Sprung, pointer events",
    steps: &[
        "The next page is ready as a picture, at full size. A shape is filled with it, so only a strip at the edge shows.",
        "The shape is a straight ledge with a bulge. A single number, the progress, sets the ledge, the height and the reach of the bulge.",
        "The bulge grows first and the ledge follows later. The liquid seems to stick to your finger before the rest gives in.",
        "A spring moves that number and every frame draws a new outline. On release another spring takes over with the speed of your hand.",
        "Near the end the bulge swings a little past flat and back, like water that hits the far wall.",
        "Then the new page becomes the real one, and fresh waves slide in from both edges.",
    ],
    sources: &[
        Source {
            title: "Liquid Swipe by Cuberto",
            detail: "The original for iOS: a wave-shaped layer mask (MIT).",
            url: "https://github.com/Cuberto/liquid-swipe",
        },
        Source {
            title: "LiquidSwipe by Exyte",
            detail: "The same idea as a SwiftUI Shape (MIT).",
            url: "https://github.com/exyte/LiquidSwipe",
        },
        Source {
            title: "Liquid Swipe in After Effects",
            detail: "Cuberto on the design and its springs.",
            url: "https://cuberto.com/blog/liquid-swipe-animation-in-after-effects/",
        },
        Source {
            title: "Animation in React: LiquidSwipe",
            detail: "A rebuild for the web, explained step by step.",
            url: "https://lexanth.github.io/blog/liquid-swipe",
        },
    ],
};

#[derive(PartialEq)]
pub struct LiquidSwipePage;

impl Component for LiquidSwipePage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(LiquidSwipeScene::new);
        let index = use_state(|| 0usize);
        // With Reduce Motion the stage draws only while a wave is pulled and settles.
        let is_moving = use_state(|| false);
        let turns = use_hook(|| Rc::new(Cell::new(0u32)));
        let size = use_hook(|| Rc::new(Cell::new((1.0f32, 1.0f32))));
        let start = use_hook(|| Rc::new(Cell::new(Point::default())));
        let is_drag = use_hook(|| Rc::new(Cell::new(false)));
        let press = use_hook(Press::default);
        let focus = use_a11y();
        let is_still = *use_reduced_motion().read();
        scene.borrow_mut().is_still = is_still;
        use_drop({
            let turns = turns.clone();
            move || turns.set(0)
        });

        let show = {
            let scene = scene.clone();
            move || {
                let mut index = index;
                let shown = scene.borrow().index;
                index.set_if_modified(shown);
            }
        };
        // Runs `action` after `seconds` unless the page is gone or something was started since.
        let later = move |seconds: f64, action: Box<dyn Fn()>| {
            turns.set(turns.get() + 1);
            let (started, turns) = (turns.get(), turns.clone());
            Timers::get().after(Duration::from_secs_f64(seconds), move || {
                if turns.get() == started {
                    action();
                }
            });
        };
        let settle = {
            let (scene, show, later) = (scene.clone(), show.clone(), later);
            move |turns_page: bool| {
                show();
                let (scene, show) = (scene.clone(), show.clone());
                if turns_page {
                    later(
                        TURN,
                        Box::new(move || {
                            scene.borrow_mut().land();
                            show();
                        }),
                    );
                } else if is_still {
                    later(
                        2.0,
                        Box::new(move || {
                            let mut is_moving = is_moving;
                            is_moving.set_if_modified(false);
                        }),
                    );
                }
            }
        };
        let turn = {
            let (scene, settle) = (scene.clone(), settle.clone());
            move |side: Side| {
                focus.request_focus();
                let turns_page = scene.borrow_mut().turn(side);
                settle(turns_page);
            }
        };
        let (dragged, released, tap) = (scene.clone(), scene.clone(), turn.clone());
        let (drag_size, release_size) = (size.clone(), size.clone());
        let (drag_start, has_moved) = (start.clone(), is_drag.clone());
        let (keyed, adjusted) = (turn.clone(), turn.clone());
        let place = &PLACES[*index.read()];
        let value = format!(
            "{}. {} Page {} of {}",
            place.title,
            place.line,
            *index.read() + 1,
            PLACES.len()
        );
        let stage = press
            .attach(
                rect().expanded().a11y_id(focus),
                move |drag| {
                    let way = drag.translation;
                    if way == Point::default() {
                        drag_start.set(drag.location);
                    }
                    // `DragGesture(minimumDistance: 3)`.
                    if !has_moved.get() && way.length() < 3.0 {
                        return;
                    }
                    if !has_moved.replace(true) {
                        focus.request_focus();
                    }
                    let mut is_moving = is_moving;
                    is_moving.set_if_modified(true);
                    let mut scene = dragged.borrow_mut();
                    scene.drag(drag_start.get(), drag.location, drag_size.get());
                },
                move |drag| {
                    if is_drag.replace(false) {
                        let width = release_size.get().0;
                        let turns_page = released.borrow_mut().release(drag.velocity.x, width);
                        settle(turns_page);
                    } else {
                        let side = (released.borrow()).handle_at(drag.location, release_size.get());
                        if let Some(side) = side {
                            tap(side);
                        }
                    }
                },
            )
            .on_sized(move |event: Event<SizedEventData>| {
                size.set((event.area.width(), event.area.height()));
            })
            .a11y_focusable(true)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                match event.key {
                    Key::Named(NamedKey::ArrowLeft) => keyed(Side::Leading),
                    Key::Named(NamedKey::ArrowRight) => keyed(Side::Trailing),
                    _ => return,
                }
                event.stop_propagation();
                event.prevent_default();
            })
            .a11y_role(AccessibilityRole::Slider)
            .a11y_alt("Pages")
            .a11y_builder(move |node| {
                node.set_value(value.clone());
                node.add_action(AccessibilityAction::Increment);
                node.add_action(AccessibilityAction::Decrement);
            })
            .on_accessibility_action(
                move |event: Event<AccessibilityActionEventData>| match event.action {
                    AccessibilityAction::Increment => adjusted(Side::Trailing),
                    AccessibilityAction::Decrement => adjusted(Side::Leading),
                    _ => {}
                },
            )
            .child(AnimatedCanvas::new(scene).paused(is_still && !*is_moving.read()));

        let arrow = |title: &'static str, symbol: &'static str, side: Side| {
            let turn = turn.clone();
            Button::new(title)
                .label(move || Image::system(Symbol::Named(symbol)).cap_centered())
                .style(|style| ButtonStyle {
                    height: 22.0,
                    ..style
                })
                .width(Size::px(34.0))
                .on_press(move |()| turn(side))
        };
        let dots = (0..PLACES.len()).map(|page| {
            PageDot {
                is_current: page == *index.read(),
            }
            .into_element()
        });
        IdeaPage::new()
            .stage(stage)
            .control(arrow("Previous Page", "chevron.left", Side::Leading))
            .control(HStack::new().spacing(7.0).children(dots))
            .control(arrow("Next Page", "chevron.right", Side::Trailing))
    }
}

/// SwiftUI's `.snappy`.
const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

#[derive(PartialEq)]
struct PageDot {
    is_current: bool,
}

impl Component for PageDot {
    fn render(&self) -> impl IntoElement {
        let share = use_animated(f32::from(u8::from(self.is_current)), SNAPPY);
        // SwiftUI's primary and tertiary on this glass, as they come out on screen.
        let (rest, current) = match bk::theme::resolved().scheme.is_dark() {
            true => (0.10, 0.22),
            false => (0.14, 0.24),
        };
        let ink = Palette::current().label;
        rect()
            .width(Size::px(7.0 + 13.0 * share))
            .height(Size::px(7.0))
            .corner_radius(3.5)
            .background(bk::theme::color(Rgba {
                a: ink.a * (rest + (current - rest) * share),
                ..ink
            }))
    }
}

#[cfg(test)]
mod tests {
    use bk::testing::TestWindow;

    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    fn frames(window: &mut TestWindow, count: usize) {
        for _ in 0..count {
            window.runner.poll(FRAME, FRAME);
            window.runner.render_to_surface();
            std::thread::sleep(FRAME);
        }
    }

    #[test]
    fn a_drag_pours_the_next_page_in() {
        let app = Application::new("local.bk-demo.test")
            .window("Page", || LiquidSwipePage.into_element());
        let mut window = TestWindow::new(app, Size2D::new(770.0, 668.0));
        std::fs::create_dir_all("build/shots").unwrap();
        frames(&mut window, 4);
        window.runner.press_cursor((765.0, 345.0));
        for (index, x) in [60.0, 200.0, 420.0].into_iter().enumerate() {
            window.runner.move_cursor((765.0 - x, 345.0));
            frames(&mut window, 20);
            window
                .runner
                .render_to_file(format!("build/shots/test-liquid-{index}.png"));
        }
        window.runner.release_cursor((345.0, 345.0));
        for index in 3..8 {
            frames(&mut window, 18);
            window
                .runner
                .render_to_file(format!("build/shots/test-liquid-{index}.png"));
        }
    }
}

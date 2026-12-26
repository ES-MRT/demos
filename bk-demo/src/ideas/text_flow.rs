use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, Canvas, CanvasContext, SystemFont, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::platform::Timers;
use bk::prelude::*;
use skia_safe::{Color4f, Point};
use torin::prelude::{Content, Position};

use super::fluid_ink::titled_button;
use super::picture::solid;
use super::text_flow_scene::{HEADLINE, HYPHEN_PLACE, PARAGRAPHS, QUOTE, TextFlowScene, paper};
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::TextFlow,
    elements: "Stage, Skia's shaper and glyph runs, DragGesture, accessibility nodes",
    steps: &[
        "Setting text has a slow part and a fast part. The slow part turns letters into glyphs and measures them. It happens once, when the page opens.",
        "What remains is a list of positions and a list of places where a line may end. Fitting a line is a search in that list, plain arithmetic.",
        "Each line is a horizontal band. A lamp that touches the band blocks the widest slice of its circle inside it, plus some air.",
        "Blocked parts are cut out of the column. Every piece that is left and wide enough gets text, so a sentence goes on across the lamp.",
        "The spare room of a line goes between its words, up to a limit. Long words may break with a hyphen, which keeps narrow gaps even.",
        "This runs again for every frame. The lamps know nothing about text, and the text only sees circles and rectangles.",
    ],
    sources: &[
        Source {
            title: "Pretext, The Editorial Engine",
            detail: "Cheng Lou's demo page that sets text around drifting orbs in a browser.",
            url: "https://github.com/chenglou/pretext/blob/main/pages/demos/editorial-engine.ts",
        },
        Source {
            title: "Hacker News on the demo",
            detail: "Readers want to stop the motion with one click and to read to the end.",
            url: "https://news.ycombinator.com/item?id=47551254",
        },
        Source {
            title: "Pretext Demos",
            detail: "Experiments by somnai-dreams with the same library.",
            url: "https://github.com/somnai-dreams/pretext-demos",
        },
        Source {
            title: "NSTextContainer.exclusionPaths",
            detail: "The way TextKit wraps text around shapes.",
            url: "https://developer.apple.com/documentation/appkit/nstextcontainer/exclusionpaths",
        },
    ],
};

#[derive(PartialEq)]
pub struct TextFlowPage;

impl Component for TextFlowPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(TextFlowScene::new);
        let mut is_paused = use_state(|| false);
        let grabbed = use_state(|| None::<usize>);
        let mut is_over_lamp = use_state(|| false);
        // Asks for one more frame while the clock is stopped.
        let mut nudges = use_state(|| 0u32);
        nudges.read();
        let focus = use_a11y();
        let reduce_motion = *use_reduced_motion().read();
        let is_still = *is_paused.read() || reduce_motion;
        let is_dark = bk::theme::resolved().scheme.is_dark();
        {
            let mut scene = scene.borrow_mut();
            scene.is_dark = is_dark;
            scene.is_still = is_still;
            scene.held = *grabbed.read();
        }

        let (held, thrown, over, nudged) =
            (scene.clone(), scene.clone(), scene.clone(), scene.clone());
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| {
                        let mut grabbed = grabbed;
                        let lamps = &mut held.borrow_mut().lamps;
                        if grabbed.peek().is_none() {
                            focus.request_focus();
                            grabbed.set_if_modified(lamps.index_at(drag.start_location.into()));
                        }
                        if let Some(lamp) = *grabbed.peek() {
                            lamps.drag(lamp, drag.location.into());
                        }
                    })
                    .on_ended(move |drag: DragValue| {
                        if let Some(lamp) = *grabbed.peek() {
                            let velocity = Point::from(drag.velocity) * 1000.0;
                            thrown.borrow_mut().lamps.release(lamp, velocity);
                        }
                        let mut grabbed = grabbed;
                        grabbed.set_if_modified(None);
                    }),
            )
            .on_continuous_hover(move |phase| {
                is_over_lamp.set_if_modified(match phase {
                    HoverPhase::Active(place) => {
                        over.borrow().lamps.index_at(place.into()).is_some()
                    }
                    HoverPhase::Ended => false,
                });
            })
            .cursor(if grabbed.read().is_some() {
                CursorIcon::Grabbing
            } else if *is_over_lamp.read() {
                CursorIcon::Grab
            } else {
                CursorIcon::Default
            })
            .a11y_focusable(true)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let by = match event.key {
                    Key::Named(NamedKey::ArrowLeft) => (-24.0, 0.0),
                    Key::Named(NamedKey::ArrowRight) => (24.0, 0.0),
                    Key::Named(NamedKey::ArrowUp) => (0.0, -24.0),
                    Key::Named(NamedKey::ArrowDown) => (0.0, 24.0),
                    _ => return,
                };
                nudged.borrow_mut().lamps.nudge(by.into());
                *nudges.write() += 1;
                event.stop_propagation();
                event.prevent_default();
            })
            .a11y_role(AccessibilityRole::Article)
            .a11y_alt(HEADLINE)
            .child(AnimatedCanvas::new(scene.clone()).paused(is_still && grabbed.read().is_none()))
            .child(StoryForScreenReaders);

        let scattered = scene.clone();
        let [r, g, b] = paper(is_dark);
        let (play, play_symbol) = match is_still {
            true => ("Drift", "play.fill"),
            false => ("Hold Still", "pause.fill"),
        };
        IdeaPage::new()
            .stage(stage)
            .above_controls(rect().expanded().background(bk::theme::color(Rgba {
                r,
                g,
                b,
                a: 1.0,
            })))
            .control(
                titled_button(play, play_symbol, 24.0)
                    .on_press(move |()| is_paused.toggle())
                    .disabled(reduce_motion),
            )
            .control(
                titled_button("Move Lamps", "shuffle", 24.0).on_press(move |()| {
                    scattered.borrow_mut().lamps.scatter();
                    *nudges.write() += 1;
                }),
            )
            .control(Effort(scene))
    }
}

/// How long it takes to set the page, read twice a second.
struct Effort(Rc<RefCell<TextFlowScene>>);

impl PartialEq for Effort {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Component for Effort {
    fn render(&self) -> impl IntoElement {
        let scene = self.0.clone();
        let text = use_state(|| scene.borrow().effort());
        let timer = use_hook(|| {
            Timers::get().every(Duration::from_millis(500), move || {
                let mut text = text;
                text.set_if_modified(scene.borrow().effort());
            })
        });
        use_drop(move || timer.invalidate());
        let revision = use_hook(|| Rc::new(Cell::new(0)));
        revision.set(revision.get() + 1);
        let ink = Palette::current().secondary_label;
        let line = SystemFont::new(13.0)
            .monospaced_digit()
            .resolve(&text.read(), f32::INFINITY);
        rect()
            .width(Size::px(line.width))
            .height(Size::px(16.0))
            .child(Canvas::new(
                revision.get(),
                move |context: &mut CanvasContext| {
                    let ink = solid(Color4f::new(ink.r, ink.g, ink.b, ink.a));
                    line.draw(context.canvas, (0.0, 12.5 - line.baseline), &ink);
                },
            ))
    }
}

/// The story as plain text, which the glyphs on the stage are not.
#[derive(PartialEq)]
struct StoryForScreenReaders;

impl Component for StoryForScreenReaders {
    fn render(&self) -> impl IntoElement {
        let part = |role: AccessibilityRole, text: String| {
            rect()
                .width(Size::fill())
                .height(Size::flex(1.0))
                .a11y_role(role)
                .a11y_alt(text)
                .into_element()
        };
        rect()
            .position(Position::new_absolute().left(0.0).top(0.0))
            .expanded()
            .content(Content::Flex)
            .interactive(false)
            .child(part(AccessibilityRole::Heading, HEADLINE.into()))
            .children(PARAGRAPHS.map(|paragraph| {
                let text = paragraph.replace(HYPHEN_PLACE, "");
                part(AccessibilityRole::Paragraph, text)
            }))
            .child(part(AccessibilityRole::Paragraph, QUOTE.into()))
    }
}

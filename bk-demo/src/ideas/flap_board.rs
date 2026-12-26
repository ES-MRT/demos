use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, Canvas, CanvasContext, use_drawing};
use bk::gesture::{DragGesture, DragValue};
use bk::platform::Timers;
use bk::prelude::*;

use super::flap_board_clatter::Clatter;
use super::flap_board_scene::{FlapBoardScene, draw_wall};
use super::fluid_ink::titled_button;
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FlapBoard,
    elements: "Stage, an SkSL shader, Skia's shaper, AVAudioEngine, TextField, Button",
    steps: &[
        "Every cell has a drum with 59 flaps: a blank, the letters, digits, signs and seven colours. It turns one way only, so B to A is nearly a full turn.",
        "That is why the cells finish at different times. Nobody drew that rhythm, it comes from the distances on the drum.",
        "A flap shows the upper half of one letter on its front and the lower half of the next letter on its back. Halfway down the picture changes.",
        "The falling half is one rectangle that turns around the middle line. Dividing by its depth makes the near edge wider, which gives the perspective.",
        "Light does the rest: the front darkens as it tips forward, the back flashes, and its shadow closes over the half below.",
        "All cells share one picture of the letters and one shader draws them all together. The app only counts flaps and angles.",
    ],
    sources: &[
        Source {
            title: "FlipOff",
            detail: "A split-flap wall for the browser, with staggered cells and colours while they turn.",
            url: "https://github.com/magnum6actual/flipoff",
        },
        Source {
            title: "Splitflap by Yannick Loriot",
            detail: "A UIKit view with four half tiles per cell and tokens in drum order.",
            url: "https://github.com/yannickl/Splitflap",
        },
        Source {
            title: "Split-Flap Display by Scott Bezek",
            detail: "Plans and firmware for a real one, driven by stepper motors.",
            url: "https://github.com/scottbez1/splitflap",
        },
        Source {
            title: "Split-Flap Display on Wikipedia",
            detail: "Where the boards were used, and why people miss the sound.",
            url: "https://en.wikipedia.org/wiki/Split-flap_display",
        },
    ],
};

#[derive(PartialEq)]
pub struct FlapBoardPage;

impl Component for FlapBoardPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(FlapBoardScene::new);
        let text = use_state(String::new);
        let mut has_sound = use_state(|| false);
        let mut spoken = use_state(|| scene.borrow().spoken());
        let mut size = use_state(|| (0.0f32, 0.0f32));
        scene.borrow_mut().is_still = *use_reduced_motion().read();
        // The board changes its message by itself.
        let heard = scene.clone();
        let timer = use_hook(move || {
            Timers::get().every(Duration::from_millis(500), move || {
                let mut spoken = spoken;
                spoken.set_if_modified(heard.borrow().spoken());
            })
        });
        let silenced = scene.clone();
        use_drop(move || {
            timer.invalidate();
            silenced.borrow_mut().clatter.set_on(false);
        });

        let shown = scene.clone();
        let show = Callback::new(move |()| {
            let words = text.peek().clone();
            if !words.trim().is_empty() {
                let mut scene = shown.borrow_mut();
                scene.show_words(words);
                spoken.set_if_modified(scene.spoken());
            }
        });
        let advanced = scene.clone();
        let next = Callback::new(move |()| {
            let mut scene = advanced.borrow_mut();
            scene.show_next();
            spoken.set_if_modified(scene.spoken());
        });
        let (spun, next_action) = (scene.clone(), next.clone());
        let message = spoken.read().clone();
        let stage =
            rect()
                .expanded()
                .gesture(DragGesture::new().minimum_distance(0.0).on_changed(
                    move |drag: DragValue| {
                        spun.borrow_mut().spin(drag.location.into());
                    },
                ))
                .on_sized(move |event: Event<SizedEventData>| {
                    size.set_if_modified((event.area.width(), event.area.height()));
                })
                .a11y_role(AccessibilityRole::Image)
                .a11y_alt("Split-flap board")
                .a11y_builder(move |node| {
                    node.set_value(message.as_str());
                    // A screen reader's press asks for the next message.
                    node.add_action(AccessibilityAction::Click);
                })
                .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                    if event.action == AccessibilityAction::Click {
                        next_action.call(());
                    }
                })
                .child(AnimatedCanvas::new(scene.clone()));

        let is_empty = text.read().trim().is_empty();
        let (submitted, is_on) = (show.clone(), *has_sound.read());
        IdeaPage::new()
            .stage(stage)
            .above_controls(Wall(*size.read()))
            .control(
                TextField::new(text, "Your message")
                    .width(Size::px(240.0))
                    .style(field_on_glass)
                    .on_submit(move |_| submitted.call(())),
            )
            .control(Button::new("Show").on_press(show).disabled(is_empty))
            .control(titled_button("Next Message", "forward.end", 24.0).on_press(next))
            .control(
                Button::new("Sound")
                    .label(move || {
                        Image::system(Symbol::Named(match is_on {
                            true => "speaker.wave.2",
                            false => "speaker.slash",
                        }))
                    })
                    .toggled(is_on)
                    .on_press(move |()| {
                        let is_on = !*has_sound.peek();
                        has_sound.set(scene.borrow_mut().clatter.set_on(is_on));
                    })
                    .disabled(!Clatter::IS_AVAILABLE)
                    .help("Clatter"),
            )
    }
}

/// The wall and the box on it, for a stage of this size.
#[derive(PartialEq)]
struct Wall((f32, f32));

impl Component for Wall {
    fn render(&self) -> impl IntoElement {
        let revision = use_hook(|| Rc::new(Cell::new(0)));
        revision.set(revision.get() + 1);
        let (size, is_dark) = (self.0, bk::theme::resolved().scheme.is_dark());
        Canvas::new(revision.get(), move |context: &mut CanvasContext| {
            draw_wall(context, size, is_dark);
        })
    }
}

/// SwiftUI's rounded text field on glass: a shade of the bar without an edge.
pub(super) fn field_on_glass(style: TextFieldStyle) -> TextFieldStyle {
    let shade = match bk::theme::resolved().scheme.is_dark() {
        true => Rgba::rgba8(255, 255, 255, 0.06),
        false => Rgba::rgba8(0, 0, 0, 0.04),
    };
    TextFieldStyle {
        background: StateValue::new(ShapeStyle::Color(shade)),
        border: StateValue::new(ShapeStyle::Clear).focused(ShapeStyle::Accent),
        ..style
    }
}

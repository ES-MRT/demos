use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::platform::Timers;
use bk::prelude::*;
use skia_safe::Point;

use super::fluid_ink_scene::FluidInkScene;
use crate::layout::{IdeaPage, Source, Study, labeled};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FluidInk,
    elements: "Stage, SkSL passes over textures, Skia's blur, DragGesture",
    steps: &[
        "Two grids cover the stage. A coarse one stores which way the water flows in every cell, a fine one stores how much ink of which colour is there.",
        "A stroke drags the water near it along and leaves ink. The mark fades out as a soft bell shape, and follows the whole line between two pointer positions, so quick strokes have no gaps.",
        "Water cannot be squeezed. The program measures where the flow piles up, solves for the pressure that would push it apart, 24 rounds of averaging with the neighbours, and subtracts that push. What stays is a flow that can only go round, and that makes the whirls.",
        "To move the ink, each cell looks backwards along the flow and fetches what was there a moment ago. This cannot blow up, however fast the water runs.",
        "The coarse grid blurs small whirls away. Vorticity confinement finds their centres and spins them up a little. The Swirl slider sets how much.",
        "On light paper ink takes light away, so two colours on top of each other get darker. In dark mode the same ink gives off light: colours add up, and two blurs of a small copy make the glow.",
    ],
    sources: &[
        Source {
            title: "WebGL Fluid Simulation by Pavel Dobryakov",
            detail: "The order of the passes, warm-started pressure and the bloom.",
            url: "https://github.com/PavelDoGreat/WebGL-Fluid-Simulation",
        },
        Source {
            title: "GPU Gems, Chapter 38 by Mark Harris",
            detail: "The equations as passes over textures.",
            url: "https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu",
        },
        Source {
            title: "Real-Time Fluid Dynamics for Games by Jos Stam",
            detail: "Looking backwards, the step that keeps it stable.",
            url: "https://www.dgp.toronto.edu/public_user/stam/reality/Research/pdf/GDC03.pdf",
        },
    ],
};

/// Linear RGB of the inks of each palette.
const PALETTES: [(&str, [[f32; 3]; 3]); 4] = [
    (
        "Lagoon",
        [[0.0, 0.30, 0.75], [0.0, 0.62, 0.60], [0.85, 0.10, 0.35]],
    ),
    (
        "Ember",
        [[0.90, 0.16, 0.05], [0.95, 0.52, 0.05], [0.45, 0.05, 0.30]],
    ),
    (
        "Orchard",
        [[0.12, 0.58, 0.22], [0.92, 0.62, 0.08], [0.80, 0.14, 0.18]],
    ),
    (
        "Dusk",
        [[0.22, 0.24, 0.62], [0.55, 0.20, 0.66], [0.20, 0.42, 0.60]],
    ),
];

#[derive(PartialEq)]
pub struct FluidInkPage;

impl Component for FluidInkPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(FluidInkScene::new);
        let palette = use_state(|| 0usize);
        let swirl = use_state(|| 0.5f32);
        let mut is_paused = use_state(|| false);
        // With Reduce Motion the water moves only while the user does something, and settles afterwards.
        let is_stirred = use_state(|| false);
        let stirs = use_hook(|| Rc::new(Cell::new(0u32)));
        let height = use_hook(|| Rc::new(Cell::new(1.0f32)));
        let last = use_hook(|| Rc::new(Cell::new(None::<(Point, Instant)>)));
        let reduce_motion = *use_reduced_motion().read();
        {
            let mut scene = scene.borrow_mut();
            scene.inks = PALETTES[*palette.read()].1;
            scene.swirl = *swirl.read();
            scene.is_dark = bk::theme::resolved().scheme.is_dark();
            scene.draws_by_itself = !reduce_motion;
        }

        // Lets the water move, also when it was paused or stands still for Reduce Motion.
        let turn = stirs.clone();
        let stir = Rc::new(move || {
            let (mut is_paused, mut is_stirred) = (is_paused, is_stirred);
            is_paused.set_if_modified(false);
            is_stirred.set_if_modified(true);
            turn.set(turn.get() + 1);
            let (started, turn) = (turn.get(), turn.clone());
            Timers::get().after(Duration::from_millis(2500), move || {
                let mut is_stirred = is_stirred;
                if turn.get() == started {
                    is_stirred.set(false);
                }
            });
        });
        use_drop(move || stirs.set(0));

        let (moved_scene, stroke_stir, moved_height, before) =
            (scene.clone(), stir.clone(), height.clone(), last.clone());
        let move_to = Rc::new(move |point: Point, amount: f32| {
            let now = Instant::now();
            let from = before.replace(Some((point, now)));
            if amount > 0.0 && (from.is_none() || !*is_stirred.peek() || *is_paused.peek()) {
                stroke_stir();
            }
            // The release repeats the last place.
            if let Some((from, time)) = from.filter(|(from, _)| *from != point) {
                let scale = 1.0 / moved_height.get();
                moved_scene.borrow_mut().stroke(
                    from * scale,
                    point * scale,
                    (now - time).as_secs_f32(),
                    amount,
                );
            }
        });

        let (dropped, drop_stir) = (scene.clone(), stir.clone());
        let drop_ink = Callback::new(move |()| {
            dropped.borrow_mut().drop_ink();
            drop_stir();
        });
        let clear_scene = scene.clone();

        let (drawn, lifted, left, hover) = (move_to.clone(), last.clone(), last, move_to);
        let action = drop_ink.clone();
        let is_still = *is_paused.read() || (reduce_motion && !*is_stirred.read());
        let stage = rect()
            .expanded()
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| drawn(drag.location.into(), 0.22))
                    .on_ended(move |_: DragValue| lifted.set(None)),
            )
            // Without a press the pointer only stirs.
            .on_continuous_hover(move |phase| match phase {
                HoverPhase::Active(place) if !reduce_motion => hover(place.into(), 0.0),
                HoverPhase::Active(_) => {}
                HoverPhase::Ended => left.set(None),
            })
            .on_sized(move |event: Event<SizedEventData>| {
                height.set(event.area.height().max(1.0));
            })
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Ink swirling in water")
            // A screen reader's press drops ink.
            .a11y_builder(|node| node.add_action(AccessibilityAction::Click))
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                if event.action == AccessibilityAction::Click {
                    action.call(());
                }
            })
            .child(AnimatedCanvas::new(scene).paused(is_still));

        let (play, play_symbol) = match *is_paused.read() {
            true => ("Play", "play.fill"),
            false => ("Pause", "pause.fill"),
        };
        let picker = (PALETTES.iter())
            .fold(PopUpButton::new("Palette", palette), |picker, (name, _)| {
                picker.item(*name)
            });
        IdeaPage::new()
            .stage(stage)
            .control(labeled("Palette", picker.width(Size::px(98.0))))
            .control(labeled(
                "Swirl",
                Slider::new("Swirl", swirl).style(|style| SliderStyle {
                    width: 132.0,
                    ..style
                }),
            ))
            .control(
                HStack::new()
                    .child(titled_button("Drop Ink", "drop.fill", 24.0).on_press(drop_ink))
                    .child(titled_button("Clear", "trash", 25.0).on_press(move |()| {
                        clear_scene.borrow_mut().clear();
                        stir();
                    }))
                    .child(
                        Button::new(play)
                            .label(move || Image::system(Symbol::Named(play_symbol)))
                            .style(|style| ButtonStyle {
                                height: 21.0,
                                ..style
                            })
                            .on_press(move |()| is_paused.toggle())
                            .help(play),
                    ),
            )
    }
}

/// SwiftUI's button is as tall as its label asks for: `height` follows the symbol.
pub(super) fn titled_button(title: &'static str, symbol: &'static str, height: f32) -> Button {
    Button::new(title)
        .label(move || {
            HStack::new()
                .child(Image::system(Symbol::Named(symbol)))
                .child(Text::new(title))
        })
        .style(move |style| ButtonStyle { height, ..style })
}

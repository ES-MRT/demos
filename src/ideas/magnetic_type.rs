use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::prelude::*;

use super::flap_board::field_on_glass;
use super::magnetic_type_scene::{MagneticTypeScene, Mode, paper};
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;
use crate::stage_drag::location;

pub const STUDY: Study = Study {
    page: Page::MagneticType,
    elements: "Stage, Skia's variation axes and paths, TextField, SegmentedControl",
    steps: &[
        "The system font is one variable font. Weight runs from 1 to 1000 and width from 30 to 150, and every value between has its own drawing.",
        "Web pages set font-variation-settings on each letter and let the browser draw and place it again. Here each letter is read from the font once, at fifteen corners of weight and width.",
        "Those fifteen outlines have the same points in the same order. A frame only mixes the points, which is also what a variable font does inside.",
        "The distance from the pointer to a letter becomes a number from 0 to 1 along a bell curve. That number pulls a spring, so letters overshoot a little and settle.",
        "Every row must stay exactly as wide as the poster. A short search finds the width that is left for the letters far away, so they squeeze together when one swells.",
        "Push and Pull use the same bell curve to move and slant the letters. With no pointer around, a wave takes its place.",
    ],
    sources: &[
        Source {
            title: "React Bits, Variable Proximity",
            detail: "Distance to each letter, falloff curves, smoothing and an idle wave.",
            url: "https://github.com/DavidHDev/react-bits/blob/main/src/content/TextAnimations/VariableProximity/VariableProximity.jsx",
        },
        Source {
            title: "SuperHi, Reactive Type",
            detail: "A lesson that turns distance into scale and weight with one exponential.",
            url: "https://library.superhi.com/posts/how-to-make-reactive-type-as-seen-on-the-airbnb-cereal-site",
        },
        Source {
            title: "Pixelambacht, Variable Hover Effects",
            detail: "Why a changing width axis pushes the neighbours, and what to do about it.",
            url: "https://pixelambacht.nl/2017/variable-hover-effects/",
        },
    ],
};

#[derive(PartialEq)]
pub struct MagneticTypePage;

/// As many characters as a poster takes.
const LONGEST: usize = 28;

impl Component for MagneticTypePage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(MagneticTypeScene::new);
        let mut text = use_state(|| "Come Closer".to_owned());
        let mode = use_state(|| 0usize);
        // Asks for one more frame while the clock is stopped, and for a new description.
        let mut nudges = use_state(|| 0u32);
        nudges.read();
        let focus = use_a11y();
        let reduce_motion = *use_reduced_motion().read();
        let is_dark = bk::theme::resolved().scheme.is_dark();
        use_side_effect(move || {
            let end = (text.read().char_indices().nth(LONGEST)).map(|(end, _)| end);
            if let Some(end) = end {
                text.write().truncate(end);
            }
        });
        {
            let mut scene = scene.borrow_mut();
            scene.set_text(&text.read());
            scene.mode = Mode::ALL[*mode.read()].1;
            scene.is_dark = is_dark;
            scene.is_still = reduce_motion;
        }
        let spoken = scene.borrow().spoken();

        let (hovered, left, typed, adjusted) =
            (scene.clone(), scene.clone(), scene.clone(), scene.clone());
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .on_pointer_down(move |_| focus.request_focus())
            .on_pointer_move(move |event: Event<PointerEventData>| {
                let mut scene = hovered.borrow_mut();
                scene.pointer = Some(location(&event));
                if scene.spot.take().is_some() || reduce_motion {
                    *nudges.write() += 1;
                }
            })
            .on_pointer_leave(move |_| {
                left.borrow_mut().pointer = None;
                if reduce_motion {
                    *nudges.write() += 1;
                }
            })
            .a11y_focusable(true)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let mut scene = typed.borrow_mut();
                match event.key {
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => scene.move_spot(-1),
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => scene.move_spot(1),
                    Key::Named(NamedKey::Escape) => scene.spot = None,
                    _ => return,
                }
                *nudges.write() += 1;
                event.stop_propagation();
                event.prevent_default();
            })
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Poster")
            .a11y_builder(move |node| {
                node.set_value(spoken.as_str());
                node.add_action(AccessibilityAction::Increment);
                node.add_action(AccessibilityAction::Decrement);
            })
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                let step = match event.action {
                    AccessibilityAction::Increment => 1,
                    AccessibilityAction::Decrement => -1,
                    _ => return,
                };
                adjusted.borrow_mut().move_spot(step);
                *nudges.write() += 1;
            })
            .child(AnimatedCanvas::new(scene).paused(reduce_motion));

        let [r, g, b] = paper(is_dark);
        let effect = (Mode::ALL.iter()).fold(
            SegmentedControl::new("Effect", mode),
            |control, (title, _)| control.segment(*title),
        );
        IdeaPage::new()
            .stage(stage)
            .above_controls(rect().expanded().background(bk::theme::color(Rgba {
                r,
                g,
                b,
                a: 1.0,
            })))
            .control(
                TextField::new(text, "Your words")
                    .width(Size::px(220.0))
                    .style(field_on_glass),
            )
            .control(effect.style(|style| SegmentedControlStyle {
                equal_segments: true,
                ..style
            }))
    }
}

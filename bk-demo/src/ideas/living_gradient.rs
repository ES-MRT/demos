use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::platform::Timers;
use bk::prelude::*;

use super::keys::arrow;
use super::living_gradient_scene::{Lean, LivingGradientScene, PALETTES};
use crate::layout::{IdeaPage, Source, Study, labeled};
use crate::page::Page;
use crate::swatch_picker::SwatchPicker;

pub const STUDY: Study = Study {
    page: Page::LivingGradient,
    elements: "Stage, SkSL, Vertices, Slider, Switch",
    steps: &[
        "The colours sit on a grid of 5 by 4 points. A small shader fills the patches between them, so moving a point drags its colour along.",
        "Every point has a home and drifts around it on two slow waves whose lengths never line up, so the motion does not visibly repeat.",
        "The pointer pushes or pulls the homes. The push grows with distance, then dies away in a bell curve. Kept below a limit, that shape can never fold the mesh over itself.",
        "A spring takes each point to where it should be. The springs differ a little, so the sheet ripples instead of moving as one.",
        "Colours are mixed in Oklab, where a step looks as large as it is. A palette change goes around the hue circle instead of through its grey centre, and spreads out from the pointer.",
        "Grain on top hides the faint bands that eight bits leave in a slow gradient. Turn on Show Mesh to see the points at work.",
    ],
    sources: &[
        Source {
            title: "ColorfulX",
            detail: "Lakr233. Spring-driven colour points, blended in Lab with Metal.",
            url: "https://github.com/Lakr233/ColorfulX",
        },
        Source {
            title: "MulticolorGradient",
            detail: "Arthur Guibert. The SwiftUI shader that ColorfulX grew from.",
            url: "https://github.com/ArthurGuibert/SwiftUI-MulticolorGradient",
        },
        Source {
            title: "Paper Shaders: Mesh Gradient",
            detail: "Paper. Wandering spots, a swirl and film grain.",
            url: "https://github.com/paper-design/shaders/blob/main/packages/shaders/src/shaders/mesh-gradient.ts",
        },
        Source {
            title: "A Perceptual Color Space for Image Processing",
            detail: "Björn Ottosson. The article that introduced Oklab.",
            url: "https://bottosson.github.io/posts/oklab/",
        },
    ],
};

#[derive(PartialEq)]
pub struct LivingGradientPage;

impl Component for LivingGradientPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(LivingGradientScene::new);
        let palette = use_state(|| 0usize);
        let lean = use_state(|| 0usize);
        let grain = use_state(|| 0.35f32);
        let shows_mesh = use_state(|| false);
        // Counts input, so that the clock can stop between inputs when Reduce Motion is on.
        let mut stirs = use_state(|| 0u32);
        let stilled = use_state(|| 0u32);
        let focus = use_a11y();
        let is_marked = *use_focus(focus).read() == Focus::Keyboard;
        let reduce_motion = *use_reduced_motion().read();
        {
            let mut scene = scene.borrow_mut();
            scene.show(*palette.read());
            scene.mesh.lean = [Lean::Away, Lean::Towards][*lean.read()];
            scene.mesh.drifts = !reduce_motion;
            scene.grain = *grain.read();
            scene.shows_mesh = *shows_mesh.read();
            scene.marks_pointer = is_marked;
        }
        use_side_effect(move || {
            let _ = (palette.read(), lean.read());
            *stirs.write() += 1;
        });
        use_side_effect(move || {
            let stir = *stirs.read();
            Timers::get().after(Duration::from_secs(3), move || {
                let mut stilled = stilled;
                if let Some(mut stilled) = stilled.try_write() {
                    *stilled = stir;
                }
            });
        });
        let is_still = *stirs.read() == *stilled.read();
        let mut stir = move || {
            if reduce_motion {
                *stirs.write() += 1;
            }
        };

        let name = PALETTES[*palette.read()].name;
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt(format!("Gradient in the {name} palette"))
            .accessibility_hint("Use the arrow keys to move the point it leans from")
            .on_key_down({
                let scene = scene.clone();
                move |event: Event<KeyboardEventData>| {
                    if let Some((right, down)) = arrow(&event.key) {
                        scene.borrow_mut().nudge(right, down);
                        stir();
                    }
                }
            })
            .child(AnimatedCanvas::new(scene.clone()).paused(reduce_motion && is_still));
        let point_at = move |place| {
            let mut stir = stir;
            scene.borrow_mut().point_at(place);
            stir();
        };
        let dragged = point_at.clone();
        let stage = stage
            .on_continuous_hover(move |phase| {
                point_at(match phase {
                    HoverPhase::Active(place) => Some(place),
                    HoverPhase::Ended => None,
                });
            })
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| dragged(Some(drag.location))),
            );

        IdeaPage::new()
            .stage(stage)
            .control(
                PALETTES
                    .iter()
                    .fold(SwatchPicker::new("Palette", palette), |picker, palette| {
                        picker.swatch(palette.name, palette.swatch())
                    }),
            )
            .control(labeled(
                "Lean",
                SegmentedControl::new("Lean", lean)
                    .segment("Away")
                    .segment("Towards")
                    .style(|style| SegmentedControlStyle {
                        equal_segments: true,
                        ..style
                    })
                    .into_element(),
            ))
            .control(labeled(
                "Grain",
                Slider::new("Grain", grain)
                    .style(|style| SliderStyle {
                        width: 90.0,
                        ..style
                    })
                    .into_element(),
            ))
            .control(labeled(
                "Show Mesh",
                Switch::new("Show Mesh", shows_mesh)
                    .size(ControlSize::Small)
                    .into_element(),
            ))
    }
}

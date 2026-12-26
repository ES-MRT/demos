use std::cell::Cell;
use std::rc::Rc;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue};
use bk::prelude::*;
use skia_safe::Point;

use super::dithered_globe_scene::{DitheredGlobeScene, Pattern};
use crate::layout::{IdeaPage, Source, Study, labeled};
use crate::page::Page;
use crate::swatch_picker::SwatchPicker;

pub const STUDY: Study = Study {
    page: Page::DitheredGlobe,
    elements: "Stage, SkSL shaders, DragGesture, SwatchPicker",
    steps: &[
        "A shader works out how bright each point of the world is: land from layered noise, light from one sun, the shadows that globe and ring cast on each other.",
        "Then every pixel is compared with a threshold from a small tile that repeats. Brighter becomes paper, darker becomes ink. No greys are left.",
        "Bayer thresholds make a neat weave. Blue noise has no order and no clumps. This tile is made when the page opens by always filling the emptiest spot next.",
        "Pin the pattern to the screen and turn the globe: the land slides under a fixed sieve, and every dot boils. Lucas Pope met this in Return of the Obra Dinn.",
        "Pin it to the globe and each dot belongs to a place on the ground. The tile is wrapped around the ball on the six sides of a cube.",
        "Near the edge the cells look too narrow for the pixels, so they double in size there. The picture has twice the resolution of the cells, which lets them turn and keep their shape.",
    ],
    sources: &[
        Source {
            title: "Obra Dithering",
            detail: "Daniel Ilett. How to rebuild the look, and why the pattern must follow the camera.",
            url: "https://danielilett.com/2020-02-26-tut3-9-obra-dithering/",
        },
        Source {
            title: "Shader Showcase: Return of the Obra Dinn",
            detail: "Alan Zucconi. Links to Lucas Pope's own forum posts on pinning the dots to a sphere.",
            url: "https://www.alanzucconi.com/?p=10365",
        },
        Source {
            title: "Surface-Stable Fractal Dithering",
            detail: "Rune Skovbo Johansen. Dots that stay on a surface and also keep their size.",
            url: "https://github.com/runevision/Dither3D",
        },
        Source {
            title: "dithering-shader",
            detail: "Niccolò Fanton. Bayer dithering pinned to the screen, for Three.js.",
            url: "https://github.com/niccolofanton/dithering-shader",
        },
    ],
};

/// Ink and paper.
const INKS: [(&str, [f32; 3], [f32; 3]); 4] = [
    ("Bone", [0.12, 0.11, 0.10], [0.93, 0.90, 0.82]),
    ("Ember", [0.20, 0.05, 0.09], [1.00, 0.75, 0.50]),
    ("Harbor", [0.05, 0.13, 0.27], [0.80, 0.92, 0.95]),
    ("Phosphor", [0.03, 0.14, 0.11], [0.70, 0.96, 0.68]),
];

/// Two halves with a hard edge.
fn halves(ink: [f32; 3], paper: [f32; 3]) -> LinearGradient {
    let color = |[r, g, b]: [f32; 3]| bk::theme::color(Rgba { r, g, b, a: 1.0 });
    LinearGradient::new().angle(-45.0).stops([
        GradientStop::new(color(ink), 0.0),
        GradientStop::new(color(ink), 50.0),
        GradientStop::new(color(paper), 50.0),
        GradientStop::new(color(paper), 100.0),
    ])
}

#[derive(PartialEq)]
pub struct DitheredGlobePage;

impl Component for DitheredGlobePage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(DitheredGlobeScene::new);
        let pattern = use_state(|| 0usize);
        let pinned_to = use_state(|| 0usize);
        // The steps of the slider start at 0, the cells at 1 point.
        let cell = use_state(|| 1.0f32);
        let ink = use_state(|| 0usize);
        let radius = use_hook(|| Rc::new(Cell::new(1.0f32)));
        let turned = use_hook(|| Rc::new(Cell::new(Point::default())));
        let focus = use_a11y();
        let reduce_motion = *use_reduced_motion().read();
        {
            let mut scene = scene.borrow_mut();
            scene.pattern = [Pattern::BlueNoise, Pattern::Bayer][*pattern.read()];
            scene.is_pinned = *pinned_to.read() == 0;
            scene.cell = *cell.read() + 1.0;
            (_, scene.ink, scene.paper) = INKS[*ink.read()];
            scene.is_day = !bk::theme::resolved().scheme.is_dark();
            scene.is_idle_moving = !reduce_motion;
        }

        let pushed = scene.clone();
        let push = Rc::new(move |angle: f32, tilt: f32| {
            let spin = &mut pushed.borrow_mut().spin;
            if reduce_motion {
                spin.turn(angle * 0.2, tilt * 0.12);
            } else {
                spin.angle_speed += angle * 0.9;
                spin.tilt_speed += tilt * 0.5;
            }
        });
        let adjust = push.clone();

        // A finger's width on the globe turns it by as much as the ground under it.
        let (held, thrown) = (scene.clone(), scene.clone());
        let (held_radius, thrown_radius) = (radius.clone(), radius.clone());
        let let_go = turned.clone();
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| {
                        let mut scene = held.borrow_mut();
                        if !scene.is_held {
                            focus.request_focus();
                        }
                        scene.is_held = true;
                        let way = Point::from(drag.translation);
                        let step = way - turned.replace(way);
                        let radius = held_radius.get();
                        scene.spin.turn(step.x / radius, step.y / radius);
                    })
                    .on_ended(move |drag: DragValue| {
                        let_go.set(Point::default());
                        let mut scene = thrown.borrow_mut();
                        scene.is_held = false;
                        let speed = match reduce_motion {
                            true => Point::default(),
                            false => Point::from(drag.velocity) * (1000.0 / thrown_radius.get()),
                        };
                        (scene.spin.angle_speed, scene.spin.tilt_speed) = (speed.x, speed.y);
                    }),
            )
            .on_sized(move |event: Event<SizedEventData>| {
                let size = event.area;
                radius.set(DitheredGlobeScene::radius(size.width(), size.height()).max(1.0));
            })
            .a11y_focusable(true)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                match event.key {
                    Key::Named(NamedKey::ArrowLeft) => push(-1.0, 0.0),
                    Key::Named(NamedKey::ArrowRight) => push(1.0, 0.0),
                    Key::Named(NamedKey::ArrowUp) => push(0.0, -1.0),
                    Key::Named(NamedKey::ArrowDown) => push(0.0, 1.0),
                    _ => return,
                }
                event.stop_propagation();
                event.prevent_default();
            })
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Globe with a ring and a moon, in dots of two colors")
            .a11y_builder(|node| {
                node.add_action(AccessibilityAction::Increment);
                node.add_action(AccessibilityAction::Decrement);
            })
            .on_accessibility_action(
                move |event: Event<AccessibilityActionEventData>| match event.action {
                    AccessibilityAction::Increment => adjust(1.0, 0.0),
                    AccessibilityAction::Decrement => adjust(-1.0, 0.0),
                    _ => {}
                },
            )
            .child(AnimatedCanvas::new(scene));

        IdeaPage::new()
            .stage(stage)
            .control(
                SegmentedControl::new("Pattern", pattern)
                    .segment("Blue Noise")
                    .segment("Bayer")
                    .style(equal),
            )
            .control(labeled(
                "Pinned to",
                SegmentedControl::new("Pinned to", pinned_to)
                    .segment("Globe")
                    .segment("Screen")
                    .style(equal),
            ))
            .control(labeled(
                "Dots",
                Slider::stepped("Dot Size", 8, cell)
                    // Read out, not shown.
                    .labels(&["1", "2", "3", "4", "5", "6", "7", "8"])
                    .style(|style| SliderStyle {
                        width: 80.0,
                        labels: None,
                        ..style
                    }),
            ))
            .control((INKS.iter()).fold(
                SwatchPicker::new("Inks", ink),
                |picker, (name, ink, paper)| picker.swatch(name, halves(*ink, *paper)),
            ))
    }
}

fn equal(style: SegmentedControlStyle) -> SegmentedControlStyle {
    SegmentedControlStyle {
        equal_segments: true,
        ..style
    }
}

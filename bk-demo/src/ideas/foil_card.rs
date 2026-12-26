use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::prelude::*;

use super::foil_card_scene::{FINISHES, FoilCardScene};
use super::keys::{arrow, is_space};
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FoilCard,
    elements: "Stage, SkSL, Skia, Spring, SegmentedControl",
    steps: &[
        "The card is printed in layers: sky, sun, sea, border, bird and lettering. Each one is drawn with Skia and turned into a picture once, when the page opens.",
        "For every pixel, the graphics processor sends a line from your eye to a tilted rectangle. Where it hits gives the spot on the card, so the perspective is exact without any 3D model.",
        "A layer that lies deeper is read a little further along that same line. That small shift makes the sun sink behind the border and the bird float in front of it.",
        "Real foil has thousands of tiny grooves. Light from two neighboring grooves travels a different distance, and that difference decides which color survives. The shader adds up five such rainbows.",
        "Every finish uses that same rule. Only the direction of the grooves changes: straight, along contour lines, random for each flake, around the sun, or by shard.",
        "The pointer sets a target angle and a spring moves the card there. The light, the glare and the shadow on the wall all follow from the angle.",
    ],
    sources: &[
        Source {
            title: "ShaderKit",
            detail: "Foil effects for SwiftUI by James Rochabrun (MIT).",
            url: "https://github.com/jamesrochabrun/ShaderKit",
        },
        Source {
            title: "Holographic Foil Cards",
            detail: "Layers behind a window in Unity, by Daniel Ilett (MIT).",
            url: "https://github.com/daniel-ilett/shaders-holo-card",
        },
        Source {
            title: "Pokemon Cards CSS",
            detail: "The idea of pointer-driven gradients, by Simon Goellner.",
            url: "https://github.com/simeydotme/pokemon-cards-css",
        },
        Source {
            title: "CD-ROM Shader: Diffraction Grating",
            detail: "Why grooves make rainbows, by Alan Zucconi.",
            url: "https://www.alanzucconi.com/2017/07/15/cd-rom-shader-1/",
        },
    ],
};

#[derive(PartialEq)]
pub struct FoilCardPage;

impl Component for FoilCardPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(FoilCardScene::new);
        let finish = use_state(|| 0usize);
        let mut is_flipped = use_state(|| false);
        let mut width = use_state(|| f32::MAX);
        let focus = use_a11y();
        {
            let mut scene = scene.borrow_mut();
            scene.show(*finish.read());
            scene.is_flipped = *is_flipped.read();
            scene.is_dark = bk::theme::resolved().scheme.is_dark();
            scene.reduce_motion = *use_reduced_motion().read();
        }
        let mut flip = move || {
            is_flipped.toggle();
            focus.request_focus();
        };

        let side = if *is_flipped.read() { "Back" } else { "Front" };
        let value = format!("{side}, {} finish", FINISHES[*finish.read()]);
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt("Foil card, Halcyon, Keeper of the Ninth Tide")
            .a11y_builder(|node| {
                node.set_value(value);
                node.add_action(AccessibilityAction::Click);
            })
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                if event.action == AccessibilityAction::Click {
                    flip();
                }
            })
            .on_key_down({
                let scene = scene.clone();
                move |event: Event<KeyboardEventData>| {
                    if let Some((right, down)) = arrow(&event.key) {
                        scene.borrow_mut().nudge(right, down);
                    } else if is_space(&event.key) {
                        flip();
                    }
                }
            })
            .on_sized(move |event: Event<SizedEventData>| {
                width.set_if_modified(event.area.width());
            })
            .child(AnimatedCanvas::new(scene.clone()));
        let hovered = scene.clone();
        let stage = stage
            .on_continuous_hover(move |phase| {
                hovered.borrow_mut().point_at(match phase {
                    HoverPhase::Active(place) => Some(place),
                    HoverPhase::Ended => None,
                });
            })
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| {
                        focus.request_focus();
                        scene.borrow_mut().point_at(Some(drag.location));
                    })
                    .on_ended(move |drag: DragValue| {
                        if drag.translation.0.hypot(drag.translation.1) < 4.0 {
                            let mut flip = flip;
                            flip();
                        }
                    }),
            );

        // The five names side by side need this much with the room around them.
        let picker = if *width.read() >= 454.0 {
            FINISHES
                .into_iter()
                .fold(
                    SegmentedControl::new("Finish", finish),
                    SegmentedControl::segment,
                )
                .style(|style| SegmentedControlStyle {
                    equal_segments: true,
                    ..style
                })
                .into_element()
        } else {
            FINISHES
                .into_iter()
                .fold(PopUpButton::new("Finish", finish), PopUpButton::item)
                // As wide as its longest name needs.
                .width(Size::px(102.0))
                .into_element()
        };
        IdeaPage::new().stage(stage).control(picker).control(
            Button::new("Flip Card")
                .label(|| {
                    HStack::new()
                        .spacing(6.0)
                        .child(Image::system(Symbol::Named(
                            "arrow.trianglehead.2.clockwise.rotate.90",
                        )))
                        .child(Text::new("Flip Card"))
                })
                .on_press(move |_| {
                    let mut flip = flip;
                    flip();
                }),
        )
    }
}

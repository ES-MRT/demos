use std::cell::RefCell;
use std::rc::Rc;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::prelude::*;

use super::keys::{arrow, is_space};
use super::sticker_art::NAMES;
use super::sticker_peel_scene::StickerPeelScene;
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::StickerPeel,
    elements: "Stage, SkSL, Skia, Spring, PopUpButton",
    steps: &[
        "Each sticker is drawn with Skia and turned into a picture. Copies of its silhouette, moved a few points in every direction, make the white die-cut edge.",
        "The peel is a sheet wrapped around an invisible cylinder. Ahead of the cylinder the sticker is flat. On it, the sheet bends up and over. Past half a turn it runs back, upside down.",
        "The shader works backward. For each pixel it asks which points of the sheet can end up there: up to two, one above the other. It draws the lower one first, then the white back.",
        "Where you pull sets the cylinder: its axis is at a right angle to your pull, and it rolls half as far as your hand moves, like real paper folded over.",
        "The curl's shadow is the same bent shape, moved away from the light and blurred. That one detail makes it look lifted.",
        "The pointer is tested against the picture's own transparency, so empty corners do nothing. Past a certain point the glue lets go and springs carry the sticker to your hand.",
    ],
    sources: &[
        Source {
            title: "Sticker Peel Demo",
            detail: "A flat fold with layered shadows in React, by Elisha Coad (MIT).",
            url: "https://github.com/elishacoad/sticker-peel-demo",
        },
        Source {
            title: "CapWords",
            detail: "Apple on the Design Award winner that made peeling a way to collect words.",
            url: "https://developer.apple.com/articles/capwords",
        },
        Source {
            title: "Page Curl Tutorial",
            detail: "The cylinder and its four cases, from the Solar2D community.",
            url: "https://ggcrunchy.github.io/projects/GeometryArticles/PageCurl.html",
        },
        Source {
            title: "Page Curl Forum Thread",
            detail: "Where that tutorial began.",
            url: "https://forums.solar2d.com/t/page-curl-effect-using-graphics-2-0-and-shaders/335388",
        },
    ],
};

#[derive(PartialEq)]
pub struct StickerPeelPage;

impl Component for StickerPeelPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(StickerPeelScene::new);
        let selection = use_state(|| 0usize);
        let is_holding = use_state(|| false);
        let is_dragging = use_state(|| false);
        let is_over_sticker = use_state(|| false);
        let focus = use_a11y();
        {
            let mut scene = scene.borrow_mut();
            scene.is_dark = bk::theme::resolved().scheme.is_dark();
            scene.reduce_motion = *use_reduced_motion().read();
        }
        // The kit's picker writes its own state, the scene has another one that a drag changes.
        use_side_effect({
            let scene = scene.clone();
            move || scene.borrow_mut().selection = *selection.read()
        });
        type Act = Rc<dyn Fn(&mut dyn FnMut(&mut StickerPeelScene))>;
        let act: Act = Rc::new({
            let scene = scene.clone();
            move |change| {
                let (chosen, holds) = {
                    let mut scene = scene.borrow_mut();
                    change(&mut scene);
                    (scene.selection, scene.is_holding())
                };
                let (mut selection, mut is_holding) = (selection, is_holding);
                selection.set_if_modified(chosen);
                is_holding.set_if_modified(holds);
            }
        });

        let holds = *is_holding.read();
        let place = if holds { "in hand" } else { "stuck down" };
        let value = format!("{}, {place}", NAMES[*selection.read()]);
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(format!("Laptop lid with {} stickers", NAMES.len()))
            .a11y_builder(|node| {
                node.set_value(value);
                node.add_action(AccessibilityAction::Click);
            })
            // shortcut: no Move Left, Right, Up and Down actions, add them when the kit passes on accesskit's CustomAction.
            .on_accessibility_action({
                let act = act.clone();
                move |event: Event<AccessibilityActionEventData>| {
                    if event.action == AccessibilityAction::Click {
                        act(&mut |scene| scene.toggle_peel());
                    }
                }
            })
            .on_key_down({
                let act = act.clone();
                move |event: Event<KeyboardEventData>| {
                    if let Some((right, down)) = arrow(&event.key) {
                        act(&mut |scene| scene.move_held(right, down));
                    } else if is_space(&event.key) {
                        act(&mut |scene| scene.toggle_peel());
                    }
                }
            })
            .cursor(if *is_over_sticker.read() {
                CursorIcon::Grab
            } else {
                CursorIcon::Default
            })
            .child(AnimatedCanvas::new(scene.clone()))
            .child(Watcher {
                is_active: *is_dragging.read(),
                scene: Shared(scene),
                is_holding,
            });
        let (hovered, dragged, released) = (act.clone(), act.clone(), act.clone());
        let stage = stage
            .on_continuous_hover(move |phase| {
                let mut is_over_sticker = is_over_sticker;
                hovered(&mut |scene| {
                    let is_over = match phase {
                        HoverPhase::Active(place) => {
                            scene.look(place);
                            scene.has_sticker(place)
                        }
                        HoverPhase::Ended => false,
                    };
                    is_over_sticker.set_if_modified(is_over);
                });
            })
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| {
                        focus.request_focus();
                        let mut is_dragging = is_dragging;
                        is_dragging.set_if_modified(true);
                        dragged(&mut |scene| scene.drag(drag.start_location, drag.location));
                    })
                    .on_ended(move |_: DragValue| {
                        let mut is_dragging = is_dragging;
                        is_dragging.set_if_modified(false);
                        released(&mut |scene| scene.release());
                    }),
            );

        let picker = NAMES
            .into_iter()
            .fold(PopUpButton::new("Sticker", selection), PopUpButton::item)
            .disabled(holds)
            // As wide as its longest name needs.
            .width(Size::px(140.0));
        IdeaPage::new()
            .stage(stage)
            .control(picker)
            .control(rect().help("Then move it with the arrow keys").child(
                Button::new(if holds { "Stick Down" } else { "Peel Off" }).on_press({
                    let act = act.clone();
                    move |_| {
                        act(&mut |scene| scene.toggle_peel());
                        focus.request_focus();
                    }
                }),
            ))
            .control(Button::new("Tidy Up").on_press(move |_| act(&mut |scene| scene.tidy_up())))
    }
}

struct Shared(Rc<RefCell<StickerPeelScene>>);

impl PartialEq for Shared {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Tells the page when the glue lets go, which happens in a frame and not in an event.
#[derive(PartialEq)]
struct Watcher {
    is_active: bool,
    scene: Shared,
    is_holding: State<bool>,
}

impl Component for Watcher {
    fn render(&self) -> impl IntoElement {
        use_animation_timeline(self.is_active);
        let holds = self.scene.0.borrow().is_holding();
        if self.is_active && holds != *self.is_holding.peek() {
            let mut is_holding = self.is_holding;
            spawn(async move { is_holding.set_if_modified(holds) });
        }
        rect()
    }
}

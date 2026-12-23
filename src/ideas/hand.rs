use std::cell::Cell;
use std::rc::Rc;

use bk::prelude::*;

type Place = (f64, f64);

/// What the pointer does on a stage, in the stage's own points.
#[derive(Clone, Copy)]
pub enum Hand {
    /// `None` when it leaves.
    Hovers(Option<Place>),
    /// It came down at `start`. A drag goes on outside the stage.
    Drags {
        start: Place,
        now: Place,
    },
    Releases {
        start: Place,
        now: Place,
    },
}

#[derive(Default)]
struct Grip {
    /// Where the hand came down, where it is, and the stage's corner in the window.
    held: Cell<Option<(Place, Place, Place)>>,
    is_inside: Cell<bool>,
}

/// SwiftUI's `onContinuousHover` with a `DragGesture(minimumDistance: 0)`.
pub fn use_hand(stage: Rect, act: impl Fn(Hand) + 'static) -> Rect {
    let grip = use_hook(|| Rc::new(Grip::default()));
    let act = Rc::new(act);
    let minus = |a: Place, b: Place| (a.0 - b.0, a.1 - b.1);
    stage
        .on_pointer_down({
            let (grip, act) = (grip.clone(), act.clone());
            move |event: Event<PointerEventData>| {
                if event
                    .button()
                    .is_some_and(|button| button != MouseButton::Left)
                {
                    return;
                }
                let start = event.element_location().to_tuple();
                let corner = minus(event.global_location().to_tuple(), start);
                grip.held.set(Some((start, start, corner)));
                act(Hand::Drags { start, now: start });
            }
        })
        .on_pointer_move({
            let (grip, act) = (grip.clone(), act.clone());
            move |event: Event<PointerEventData>| {
                grip.is_inside.set(true);
                if grip.held.get().is_none() {
                    act(Hand::Hovers(Some(event.element_location().to_tuple())));
                }
            }
        })
        .on_pointer_leave({
            let (grip, act) = (grip.clone(), act.clone());
            move |_| {
                grip.is_inside.set(false);
                if grip.held.get().is_none() {
                    act(Hand::Hovers(None));
                }
            }
        })
        .on_global_pointer_move({
            let (grip, act) = (grip.clone(), act.clone());
            move |event: Event<PointerEventData>| {
                if let Some((start, _, corner)) = grip.held.get() {
                    let now = minus(event.global_location().to_tuple(), corner);
                    grip.held.set(Some((start, now, corner)));
                    act(Hand::Drags { start, now });
                }
            }
        })
        .on_global_pointer_up(move |_: Event<PointerEventData>| {
            if let Some((start, now, _)) = grip.held.take() {
                act(Hand::Releases { start, now });
                if !grip.is_inside.get() {
                    act(Hand::Hovers(None));
                }
            }
        })
}

/// The step to the right and down that an arrow key stands for.
pub fn arrow(key: &Key) -> Option<Place> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some((-1.0, 0.0)),
        Key::Named(NamedKey::ArrowRight) => Some((1.0, 0.0)),
        Key::Named(NamedKey::ArrowUp) => Some((0.0, -1.0)),
        Key::Named(NamedKey::ArrowDown) => Some((0.0, 1.0)),
        _ => None,
    }
}

pub fn is_space(key: &Key) -> bool {
    matches!(key, Key::Character(text) if text == " ")
}

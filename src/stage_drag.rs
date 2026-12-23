//! `DragGesture(minimumDistance: 0)`: a drag that begins where the button goes down. The kit's own begins at the first
//! move, so a click never reaches it.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Instant;

use bk::prelude::*;
use skia_safe::Point;
use torin::prelude::CursorPoint;

#[derive(Clone, Copy)]
pub struct Drag {
    pub location: Point,
    pub translation: Point,
    /// Points a second, over the last tenth of a second.
    pub velocity: Point,
}

/// The press of a view, if any. A clone is the same press.
#[derive(Clone, Default)]
pub struct Press(Rc<RefCell<Option<Track>>>);

struct Track {
    /// From the window's corner to the view's.
    origin: Point,
    start: Point,
    recent: VecDeque<(Instant, Point)>,
}

impl Track {
    fn moved(&mut self, now: Instant, location: Point) -> Drag {
        while (self.recent.front()).is_some_and(|(time, _)| (now - *time).as_secs_f32() > 0.1) {
            self.recent.pop_front();
        }
        let velocity = self
            .recent
            .front()
            .map_or(Point::default(), |(time, from)| {
                (location - *from) * (1.0 / (now - *time).as_secs_f32().max(0.001))
            });
        self.recent.push_back((now, location));
        Drag {
            location,
            translation: location - self.start,
            velocity,
        }
    }
}

fn point(at: CursorPoint) -> Point {
    Point::new(at.x as f32, at.y as f32)
}

impl Press {
    pub fn is_held(&self) -> bool {
        self.0.borrow().is_some()
    }

    /// Calls `changed` for the press and each move, also outside the view, and `ended` for the release.
    pub fn attach(
        &self,
        view: Rect,
        changed: impl Fn(Drag) + 'static,
        ended: impl Fn(Drag) + 'static,
    ) -> Rect {
        let (press, moving, release) = (self.0.clone(), self.0.clone(), self.0.clone());
        let changed = Rc::new(changed);
        let began = changed.clone();
        view.on_pointer_down(move |event: Event<PointerEventData>| {
            if !matches!(event.button(), None | Some(MouseButton::Left)) {
                return;
            }
            let start = point(event.element_location());
            let mut track = Track {
                origin: point(event.global_location()) - start,
                start,
                recent: VecDeque::new(),
            };
            let drag = track.moved(Instant::now(), start);
            *press.borrow_mut() = Some(track);
            began(drag);
        })
        .on_global_pointer_move(move |event: Event<PointerEventData>| {
            let at = point(event.global_location());
            let drag = (moving.borrow_mut().as_mut())
                .map(|track| track.moved(Instant::now(), at - track.origin));
            if let Some(drag) = drag {
                changed(drag);
            }
        })
        .on_global_pointer_up(move |event: Event<PointerEventData>| {
            let at = point(event.global_location());
            let track = release.borrow_mut().take();
            if let Some(mut track) = track {
                ended(track.moved(Instant::now(), at - track.origin));
            }
        })
    }
}

/// Where the pointer is in the view of a move event.
pub fn location(event: &PointerEventData) -> Point {
    point(event.element_location())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn velocity_forgets_what_is_older_than_a_tenth_of_a_second() {
        let start = Instant::now();
        let mut track = Track {
            origin: Point::default(),
            start: Point::default(),
            recent: VecDeque::new(),
        };
        track.moved(start, Point::default());
        let drag = track.moved(start + Duration::from_millis(50), Point::new(10.0, 0.0));
        assert!((drag.velocity.x - 200.0).abs() < 1.0);
        // Held still before the release: no throw.
        let drag = track.moved(start + Duration::from_millis(500), Point::new(10.0, 0.0));
        assert_eq!((drag.velocity.x, drag.translation.x), (0.0, 10.0));
    }
}

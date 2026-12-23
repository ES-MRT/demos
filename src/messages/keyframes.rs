//! SwiftUI's `KeyframeAnimator`: tracks of keyframes that play when a number changes.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use bk::app::use_animation_timeline;
use bk::prelude::*;
use ctdesign::cubic_bezier;

use crate::ideas::picture::{Spring, Sprung};

/// `UnitCurve`: the two control points of a Bézier curve.
pub type Curve = [f32; 4];
pub const LINEAR: Curve = [0.0, 0.0, 1.0, 1.0];
pub const EASE_IN: Curve = [0.42, 0.0, 1.0, 1.0];
pub const EASE_OUT: Curve = [0.0, 0.0, 0.58, 1.0];
pub const EASE_IN_OUT: Curve = [0.42, 0.0, 0.58, 1.0];

/// How far along `curve` is after `share` of its time.
pub fn along(curve: Curve, share: f64) -> f64 {
    let [x1, y1, x2, y2] = curve;
    if curve == LINEAR || share <= 0.0 || share >= 1.0 {
        return share.clamp(0.0, 1.0);
    }
    f64::from(cubic_bezier(x1, y1, x2, y2, share as f32))
}

/// Times are in seconds.
#[derive(Clone, Copy)]
pub enum Keyframe {
    /// `MoveKeyframe`: there at once.
    Move(f64),
    /// `LinearKeyframe`: where to, how long, on which curve.
    Linear(f64, f64, Curve),
    /// `SpringKeyframe`: where to, how long, on which spring. It ends where the spring is by then.
    Spring(f64, f64, Spring),
}

/// `KeyframeTrack`: a value and the keyframes it goes through.
pub struct Track {
    initial: f64,
    keyframes: Vec<Keyframe>,
}

impl Track {
    pub fn new(initial: f64, keyframes: impl IntoIterator<Item = Keyframe>) -> Self {
        Self {
            initial,
            keyframes: keyframes.into_iter().collect(),
        }
    }

    pub fn duration(&self) -> f64 {
        let last = |keyframe: &Keyframe| match keyframe {
            Keyframe::Move(_) => 0.0,
            Keyframe::Linear(_, duration, _) | Keyframe::Spring(_, duration, _) => *duration,
        };
        self.keyframes.iter().map(last).sum()
    }

    /// The value after `time`. The last one stays.
    pub fn value(&self, time: f64) -> f64 {
        let (mut now, mut left) = (Sprung::at(self.initial), time.max(0.0));
        for keyframe in &self.keyframes {
            match *keyframe {
                Keyframe::Move(to) => now = Sprung::at(to),
                Keyframe::Linear(to, duration, curve) => {
                    let share = along(curve, left / duration);
                    now = Sprung::at(now.value + (to - now.value) * share);
                    if left < duration {
                        break;
                    }
                    left -= duration;
                }
                // A spring takes over the speed of the spring before it.
                Keyframe::Spring(to, duration, spring) => {
                    now.move_to(to, spring, left.min(duration));
                    if left < duration {
                        break;
                    }
                    left -= duration;
                }
            }
        }
        now.value
    }
}

/// The tracks of `N` values that play together.
pub struct Timeline<const N: usize>(pub [Track; N]);

impl<const N: usize> Timeline<N> {
    pub fn duration(&self) -> f64 {
        self.0.iter().map(Track::duration).fold(0.0, f64::max)
    }

    pub fn value(&self, time: f64) -> [f64; N] {
        std::array::from_fn(|track| self.0[track].value(time))
    }
}

/// `.keyframeAnimator(initialValue:trigger:)`: `rest`, and the values of `timeline` for as long as it lasts after each
/// change of `trigger`.
pub fn use_keyframes<const N: usize>(
    trigger: usize,
    rest: [f64; N],
    timeline: impl FnOnce() -> Timeline<N>,
) -> [f64; N] {
    let clock = use_hook(|| Rc::new(Cell::new((trigger, None::<Instant>))));
    if clock.get().0 != trigger {
        clock.set((trigger, Some(Instant::now())));
    }
    let playing = clock.get().1.and_then(|start| {
        let (timeline, time) = (timeline(), start.elapsed().as_secs_f64());
        (time < timeline.duration()).then(|| timeline.value(time))
    });
    if playing.is_none() {
        clock.set((trigger, None));
    }
    use_animation_timeline(playing.is_some());
    playing.unwrap_or(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_after_springs_keep_their_speed() {
        // From SwiftUI's own `KeyframeTimeline`.
        let spring = Spring {
            duration: 0.3,
            bounce: 0.4,
        };
        let track = Track::new(
            0.0,
            [
                Keyframe::Spring(1.0, 0.1, spring),
                Keyframe::Spring(2.0, 0.4, spring),
            ],
        );
        assert!((track.duration() - 0.5).abs() < 1e-9);
        for (time, value) in [
            (0.05, 0.3456826),
            (0.1, 0.8174620),
            (0.2, 1.9093255),
            (0.3, 2.1011837),
            (0.5, 1.9917250),
            (9.0, 1.9917250),
        ] {
            assert!((track.value(time) - value).abs() < 1e-4, "{time}");
        }
    }

    #[test]
    fn a_line_starts_where_the_value_is() {
        let track = Track::new(
            0.0,
            [
                Keyframe::Move(4.0),
                Keyframe::Linear(2.0, 1.0, LINEAR),
                Keyframe::Linear(0.0, 1.0, EASE_IN_OUT),
            ],
        );
        assert_eq!(track.value(0.0), 4.0);
        assert_eq!(track.value(0.5), 3.0);
        assert!((track.value(1.5) - 1.0).abs() < 1e-3);
        assert_eq!(track.value(2.5), 0.0);
    }
}

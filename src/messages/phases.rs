//! SwiftUI's `PhaseAnimator`: a view that goes from phase to phase, round and round.

use std::time::Instant;

use bk::app::use_animation_timeline;
use bk::prelude::*;

use super::keyframes::{Curve, along};

/// Between two phases, `share` of the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phase {
    pub from: usize,
    pub to: usize,
    pub share: f64,
}

impl Phase {
    /// Where a clock that has run for `time` is, with `duration` seconds from each of `count` phases to the next.
    pub fn at(time: f64, count: usize, duration: f64, curve: Curve) -> Self {
        let steps = time.max(0.0) / duration;
        let from = steps as usize;
        Self {
            from: from % count,
            to: (from + 1) % count,
            share: along(curve, steps.fract()),
        }
    }

    /// A value that is `value(phase)` in each phase.
    pub fn mix(self, value: impl Fn(usize) -> f64) -> f64 {
        let from = value(self.from);
        from + (value(self.to) - from) * self.share
    }
}

/// `PhaseAnimator(phases) { … } animation: { … }` without a trigger. `None` while it is not `active`.
pub fn use_phases(active: bool, count: usize, duration: f64, curve: Curve) -> Option<Phase> {
    let start = use_hook(Instant::now);
    use_animation_timeline(active);
    active.then(|| Phase::at(start.elapsed().as_secs_f64(), count, duration, curve))
}

#[cfg(test)]
mod tests {
    use super::super::keyframes::EASE_IN_OUT;
    use super::*;

    #[test]
    fn phases_go_round() {
        let at = |time| Phase::at(time, 3, 0.34, EASE_IN_OUT);
        assert_eq!((at(0.0).from, at(0.0).to, at(0.0).share), (0, 1, 0.0));
        assert_eq!((at(0.8).from, at(0.8).to), (2, 0));
        let half = at(0.17).mix(|phase| if phase == 1 { 1.0 } else { 0.0 });
        assert!((half - 0.5).abs() < 1e-3);
    }
}

//! The clock of the Animations page and the curves and springs it asks for a value.

use std::f64::consts::PI;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Playing,
    Paused,
    Finished,
}

/// Knows how long a sample has run, not what it looks like. Times are in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimationPlayer {
    phase: Phase,
    elapsed: f64,
    started: Option<Instant>,
}

impl AnimationPlayer {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn elapsed(&self, now: Instant) -> f64 {
        match (self.phase, self.started) {
            (Phase::Playing, Some(started)) => {
                self.elapsed + now.saturating_duration_since(started).as_secs_f64()
            }
            _ => self.elapsed,
        }
    }

    /// Resumes when paused, otherwise plays from the start.
    pub fn play(&mut self, now: Instant) {
        if self.phase != Phase::Paused {
            self.elapsed = 0.0;
        }
        self.started = Some(now);
        self.phase = Phase::Playing;
    }

    pub fn pause(&mut self, now: Instant) {
        self.elapsed = self.elapsed(now);
        self.phase = Phase::Paused;
    }

    pub fn finish(&mut self) {
        self.phase = Phase::Finished;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Quadratic,
    Cubic,
    Quartic,
    Quintic,
    Sine,
    Exponential,
    Circular,
    Elastic,
    Back,
    Bounce,
}

impl Family {
    pub const ALL: [Self; 10] = [
        Self::Quadratic,
        Self::Cubic,
        Self::Quartic,
        Self::Quintic,
        Self::Sine,
        Self::Exponential,
        Self::Circular,
        Self::Elastic,
        Self::Back,
        Self::Bounce,
    ];

    /// `in_out` picks the softer constants that back and elastic use when they ease on both sides.
    fn ease_in(self, t: f64, in_out: bool) -> f64 {
        match self {
            Self::Quadratic => t.powi(2),
            Self::Cubic => t.powi(3),
            Self::Quartic => t.powi(4),
            Self::Quintic => t.powi(5),
            Self::Sine => 1.0 - (t * PI / 2.0).cos(),
            Self::Exponential => 2f64.powf(10.0 * (t - 1.0)),
            Self::Circular => 1.0 - (1.0 - t * t).sqrt(),
            Self::Elastic => {
                let period = if in_out { 0.45 } else { 0.3 };
                -2f64.powf(10.0 * (t - 1.0)) * ((t - 1.0 - period / 4.0) * 2.0 * PI / period).sin()
            }
            Self::Back => {
                let overshoot = if in_out { 1.70158 * 1.525 } else { 1.70158 };
                t * t * ((overshoot + 1.0) * t - overshoot)
            }
            Self::Bounce => {
                let t = 1.0 - t;
                let (centre, height) = match t * 2.75 {
                    t if t < 1.0 => (0.0, 0.0),
                    t if t < 2.0 => (1.5 / 2.75, 0.75),
                    t if t < 2.5 => (2.25 / 2.75, 0.9375),
                    _ => (2.625 / 2.75, 0.984375),
                };
                1.0 - (7.5625 * (t - centre) * (t - centre) + height)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Direction {
    pub const ALL: [Self; 3] = [Self::EaseIn, Self::EaseOut, Self::EaseInOut];

    fn title(self) -> &'static str {
        match self {
            Self::EaseIn => "Ease-In",
            Self::EaseOut => "Ease-Out",
            Self::EaseInOut => "Ease-In-Out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear,
    Shaped(Family, Direction),
    /// CSS's `ease`.
    Ease,
    /// CSS's `ease-in`, `ease-out` and `ease-in-out`.
    Css(Direction),
}

impl Easing {
    pub fn title(self) -> String {
        match self {
            Self::Linear => "Linear".into(),
            Self::Ease => "Ease".into(),
            Self::Css(direction) => direction.title().into(),
            Self::Shaped(family, direction) => format!("{} ({family:?})", direction.title()),
        }
    }

    /// Every curve in the order of the menu, in the groups that its lines make.
    pub fn groups() -> Vec<Vec<Self>> {
        let shaped = Family::ALL.map(|family| {
            Direction::ALL
                .map(|direction| Self::Shaped(family, direction))
                .to_vec()
        });
        let css = std::iter::once(Self::Ease).chain(Direction::ALL.map(Self::Css));
        std::iter::once(vec![Self::Linear])
            .chain(shaped)
            .chain([css.collect()])
            .collect()
    }

    pub fn value(self, progress: f64) -> f64 {
        if progress <= 0.0 || progress >= 1.0 {
            return progress.clamp(0.0, 1.0);
        }
        match self {
            Self::Linear => progress,
            Self::Ease => bezier(0.25, 0.1, 0.25, 1.0, progress),
            Self::Css(Direction::EaseIn) => bezier(0.42, 0.0, 1.0, 1.0, progress),
            Self::Css(Direction::EaseOut) => bezier(0.0, 0.0, 0.58, 1.0, progress),
            Self::Css(Direction::EaseInOut) => bezier(0.42, 0.0, 0.58, 1.0, progress),
            // The other directions are the ease-in half, turned around or played twice.
            Self::Shaped(family, Direction::EaseIn) => family.ease_in(progress, false),
            Self::Shaped(family, Direction::EaseOut) => 1.0 - family.ease_in(1.0 - progress, false),
            Self::Shaped(family, Direction::EaseInOut) if progress < 0.5 => {
                family.ease_in(progress * 2.0, true) / 2.0
            }
            Self::Shaped(family, Direction::EaseInOut) => {
                1.0 - family.ease_in(2.0 - progress * 2.0, true) / 2.0
            }
        }
    }
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, progress: f64) -> f64 {
    ctdesign::cubic_bezier(x1, y1, x2, y2, progress as f32).into()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedSettings {
    pub easing: Easing,
    pub milliseconds: f64,
    /// 0 repeats forever.
    pub repeat_count: f64,
    pub reverse: bool,
    pub alternate: bool,
}

impl TimedSettings {
    pub fn total_duration(&self) -> f64 {
        if self.repeat_count == 0.0 {
            f64::INFINITY
        } else {
            self.milliseconds / 1000.0 * self.repeat_count
        }
    }

    /// Where the last pass stops. An endless animation that is skipped counts as one pass.
    pub fn end_value(&self) -> f64 {
        f64::from(u8::from(
            !self.is_reversed((self.repeat_count - 1.0).max(0.0)),
        ))
    }

    pub fn value(&self, elapsed: f64) -> f64 {
        let passes = elapsed / (self.milliseconds / 1000.0);
        let progress = passes.fract();
        self.easing.value(if self.is_reversed(passes.floor()) {
            1.0 - progress
        } else {
            progress
        })
    }

    fn is_reversed(&self, pass: f64) -> bool {
        self.reverse != (self.alternate && pass % 2.0 != 0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSettings {
    pub velocity: f64,
    pub damping: f64,
    pub mass: f64,
    pub stiffness: f64,
    pub epsilon: f64,
    pub clamp: bool,
}

impl SpringSettings {
    /// A damped oscillator that starts at 0 with `velocity` and rests at 1.
    pub fn value(&self, elapsed: f64) -> f64 {
        // A mass of 0 would divide by zero.
        let mass = self.mass.max(0.001);
        let decay = self.damping / (2.0 * mass);
        let discriminant = decay * decay - self.stiffness / mass;
        let (start, speed) = (-1.0, self.velocity);
        let offset = if discriminant < 0.0 {
            let frequency = (-discriminant).sqrt();
            let sine = (speed + decay * start) / frequency;
            let (sin, cos) = (frequency * elapsed).sin_cos();
            (-decay * elapsed).exp() * (start * cos + sine * sin)
        } else if discriminant == 0.0 {
            (-decay * elapsed).exp() * (start + (speed + decay * start) * elapsed)
        } else {
            let root = discriminant.sqrt();
            let (slow, fast) = (root - decay, -root - decay);
            let slow_part = (speed - fast * start) / (slow - fast);
            slow_part * (slow * elapsed).exp() + (start - slow_part) * (fast * elapsed).exp()
        };
        1.0 + offset
    }

    /// When the sample ends: once it is settled, or once it first arrives when it is clamped.
    pub fn total_duration(&self) -> f64 {
        if self.damping <= 0.0 {
            return f64::INFINITY;
        }
        let settled = self.settled();
        if !self.clamp {
            return settled;
        }
        // shortcut: looks for the first arrival in the first minute only, solve for it if slower springs matter.
        (1..)
            .map(|step| f64::from(step) * 0.001)
            .take_while(|time| *time < settled.min(60.0))
            .find(|time| self.value(*time) >= 1.0)
            .unwrap_or(settled)
    }

    /// The times of SwiftUI's `Spring.settlingDuration`, measured: a bouncing spring settles with its envelope,
    /// any other at the first tenth of a second where it is close enough, looked for in the first 100 seconds.
    fn settled(&self) -> f64 {
        let mass = self.mass.max(0.001);
        let decay = self.damping / (2.0 * mass);
        if decay * decay < self.stiffness / mass {
            return ((1.0 + (self.velocity - decay).abs()) / self.epsilon).ln() / decay;
        }
        (1..=1002)
            .map(|tenth| f64::from(tenth) * 0.1)
            .find(|time| (self.value(*time) - 1.0).abs() < self.epsilon)
            .unwrap_or(f64::INFINITY)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const SPRING: SpringSettings = SpringSettings {
        velocity: 0.0,
        damping: 10.0,
        mass: 1.0,
        stiffness: 100.0,
        epsilon: 0.001,
        clamp: false,
    };

    // The expected numbers of the curves and springs were printed by SwiftUI's UnitCurve and Spring.

    #[track_caller]
    fn curve(easing: Easing, expected: [f64; 5]) {
        for (step, expected) in [0.1, 0.3, 0.5, 0.7, 0.9].into_iter().zip(expected) {
            let value = easing.value(step);
            assert!(
                (value - expected).abs() < 2e-4,
                "{easing:?} at {step}: {value}"
            );
        }
    }

    #[test]
    fn curves_have_the_values_of_swiftui() {
        use Direction::{EaseIn, EaseInOut, EaseOut};
        curve(
            Easing::Ease,
            [0.094795, 0.513315, 0.802403, 0.940764, 0.994316],
        );
        curve(
            Easing::Css(EaseIn),
            [0.017027, 0.129577, 0.315357, 0.554813, 0.839428],
        );
        curve(
            Easing::Css(EaseOut),
            [0.160572, 0.445187, 0.684643, 0.870423, 0.982973],
        );
        curve(
            Easing::Shaped(Family::Back, EaseIn),
            [-0.014315, -0.080199, -0.087697, 0.092868, 0.591172],
        );
        curve(
            Easing::Shaped(Family::Back, EaseInOut),
            [-0.037519, -0.078834, 0.5, 1.078834, 1.037519],
        );
        curve(
            Easing::Shaped(Family::Elastic, EaseIn),
            [0.001953, -0.003906, -0.015625, 0.125, -0.25],
        );
        curve(
            Easing::Shaped(Family::Elastic, EaseInOut),
            [0.000339, 0.023939, 0.5, 0.976061, 0.999661],
        );
        curve(
            Easing::Shaped(Family::Bounce, EaseIn),
            [0.011875, 0.069375, 0.234375, 0.319375, 0.924375],
        );
        curve(
            Easing::Shaped(Family::Sine, EaseIn),
            [0.012312, 0.108993, 0.292893, 0.546010, 0.843566],
        );
    }

    #[test]
    fn every_curve_goes_from_start_to_end() {
        let curves = Easing::groups().concat();
        assert_eq!(curves.len(), 35);
        for curve in curves {
            assert_eq!((curve.value(0.0), curve.value(1.0)), (0.0, 1.0));
        }
        assert_eq!(
            Easing::Shaped(Family::Cubic, Direction::EaseInOut).title(),
            "Ease-In-Out (Cubic)"
        );
    }

    #[test]
    fn springs_have_the_values_of_swiftui() {
        for (damping, velocity, expected) in [
            (10.0, 0.0, [0.104405, 0.849426, 1.074591, 0.999365]),
            (10.0, 10.0, [0.481751, 1.268705, 0.986648, 0.999627]),
            (20.0, 0.0, [0.090204, 0.593994, 0.959572, 0.999995]),
            (30.0, 0.0, [0.078867, 0.455504, 0.826595, 0.996196]),
        ] {
            let spring = SpringSettings {
                damping,
                velocity,
                ..SPRING
            };
            for (time, expected) in [0.05, 0.2, 0.5, 1.5].into_iter().zip(expected) {
                assert!((spring.value(time) - expected).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn springs_settle_when_swiftui_says() {
        let duration = |spring: SpringSettings| spring.total_duration();
        let near = |value: f64, expected: f64| assert!((value - expected).abs() < 1e-4, "{value}");
        near(duration(SPRING), 1.73990);
        near(
            duration(SpringSettings {
                velocity: -50.0,
                ..SPRING
            }),
            2.18662,
        );
        near(
            duration(SpringSettings {
                damping: 20.0,
                ..SPRING
            }),
            1.0,
        );
        near(
            duration(SpringSettings {
                damping: 1000.0,
                ..SPRING
            }),
            69.1,
        );
        near(
            duration(SpringSettings {
                clamp: true,
                ..SPRING
            }),
            0.242,
        );
        for (damping, stiffness) in [(0.0, 100.0), (10.0, 0.0)] {
            let endless = SpringSettings {
                damping,
                stiffness,
                ..SPRING
            };
            assert_eq!(duration(endless), f64::INFINITY);
        }
    }

    #[test]
    fn passes_repeat_turn_around_and_end() {
        let timed = TimedSettings {
            easing: Easing::Linear,
            milliseconds: 1000.0,
            repeat_count: 2.0,
            reverse: false,
            alternate: true,
        };
        assert_eq!(timed.total_duration(), 2.0);
        assert_eq!((timed.value(0.25), timed.value(1.25)), (0.25, 0.75));
        assert_eq!(timed.end_value(), 0.0);
        let endless = TimedSettings {
            repeat_count: 0.0,
            ..timed
        };
        assert_eq!(
            (endless.total_duration(), endless.end_value()),
            (f64::INFINITY, 1.0)
        );
    }

    #[test]
    fn a_pause_keeps_the_time_and_play_starts_over() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut player = AnimationPlayer::default();
        player.play(at(0));
        player.pause(at(2));
        assert_eq!(player.elapsed(at(9)), 2.0);
        player.play(at(10));
        assert_eq!(player.elapsed(at(11)), 3.0);
        player.finish();
        player.play(at(20));
        assert_eq!(player.elapsed(at(21)), 1.0);
    }
}

//! The curves of the Messages window and the paths that depend on nothing but time.

use bk::animation::{
    Keyframe::*,
    KeyframeTimeline, KeyframeTrack, Spring as Bounce,
    UnitCurve::{self, EaseIn, EaseInOut},
};
use bk::prelude::Animation;
use skia_safe::Color4f;

use super::store::MessageEffect;
use crate::ideas::picture::rgb;

const fn spring(duration_ms: u64, bounce: f32) -> Animation {
    Animation::Spring {
        duration_ms,
        bounce,
    }
}

/// A new bubble, and the others that make room for it.
pub const ARRIVE: Animation = spring(500, 0.24);
/// Three dots that become a text.
pub const MORPH: Animation = spring(420, 0.3);
/// Reactions.
pub const POP: Animation = spring(380, 0.45);
/// A picture that fills the window.
pub const ZOOM: Animation = spring(500, 0.16);
pub const SETTLE: Animation = spring(300, 0.0);
/// `.snappy(duration: 0.2)`.
pub const SNAPPY: Animation = spring(200, 0.15);

fn ease_out(share: f32) -> f32 {
    UnitCurve::EaseOut.value(share)
}

/// `.easeOut(duration:)`.
pub const fn easing_out(duration_ms: u64) -> Animation {
    Animation::Custom {
        duration_ms,
        curve: ease_out,
    }
}

/// How a bubble is held for a moment: its scale, its degrees and its opacity.
pub const REST: [f64; 3] = [1.0, 0.0, 1.0];

/// The keyframes of the bubble that carries an effect.
pub fn keyframes(effect: Option<MessageEffect>, is_mine: bool) -> KeyframeTimeline<3> {
    let side = if is_mine { 1.0 } else { -1.0 };
    let [scale, degrees, opacity] = match effect {
        Some(MessageEffect::Slam) => [
            vec![
                Move(3.2),
                Linear(0.94, 0.24, EaseIn),
                Spring(1.0, 0.5, Bounce::new(0.3, 0.4)),
            ],
            vec![
                Move(-9.0 * side),
                Linear(2.0 * side, 0.24, EaseIn),
                Spring(0.0, 0.5, Bounce::new(0.3, 0.5)),
            ],
            vec![Move(0.0), Linear(1.0, 0.18, UnitCurve::Linear)],
        ],
        Some(MessageEffect::Loud) => {
            let mut turns = vec![Linear(0.0, 0.42, UnitCurve::Linear)];
            turns.extend((0..6).map(|turn| {
                let to = if turn % 2 == 0 { 2.5 } else { -2.5 };
                Linear(to, 0.08, UnitCurve::Linear)
            }));
            turns.push(Linear(0.0, 0.06, UnitCurve::Linear));
            [
                vec![
                    Move(0.4),
                    Spring(1.9, 0.42, Bounce::new(0.4, 0.35)),
                    Linear(1.9, 0.5, UnitCurve::Linear),
                    Spring(1.0, 0.6, Bounce::new(0.45, 0.2)),
                ],
                turns,
                vec![],
            ]
        }
        Some(MessageEffect::Gentle) => [
            vec![
                Move(0.45),
                Linear(0.5, 0.7, EaseInOut),
                Linear(1.0, 1.1, EaseInOut),
            ],
            vec![],
            vec![Move(0.2), Linear(1.0, 0.9, EaseInOut)],
        ],
        _ => [vec![], vec![], vec![]],
    };
    KeyframeTimeline::new([
        KeyframeTrack::new(REST[0], scale),
        KeyframeTrack::new(REST[1], degrees),
        KeyframeTrack::new(REST[2], opacity),
    ])
}

/// How far down a bubble is that a slam pushes away, `distance` bubbles from it.
pub fn recoil(distance: usize) -> KeyframeTimeline<1> {
    let distance = distance as f64;
    let strength = 16.0 / (1.0 + distance * 0.35);
    KeyframeTimeline::new([KeyframeTrack::new(
        0.0,
        [
            Linear(0.0, 0.22 + distance * 0.025, UnitCurve::Linear),
            Linear(-strength, 0.09, UnitCurve::EaseOut),
            Spring(0.0, 0.7, Bounce::new(0.4, 0.45)),
        ],
    )])
}

/// How long an effect plays, in seconds.
pub fn duration(effect: MessageEffect) -> f64 {
    match effect {
        MessageEffect::Ripple => 2.4,
        MessageEffect::Shake => 1.6,
        MessageEffect::Jitter => 2.2,
        MessageEffect::Balloons => 6.0,
        MessageEffect::Confetti => 5.0,
        MessageEffect::Fireworks => 5.5,
        _ => 1.8,
    }
}

/// How far a letter is from its place, `time` seconds after the start.
pub fn letter_offset(index: usize, effect: MessageEffect, time: f64) -> (f64, f64) {
    let left = duration(effect) - time;
    if time <= 0.0 || left <= 0.0 {
        return (0.0, 0.0);
    }
    match effect {
        MessageEffect::Ripple => {
            let step = (time - index as f64 * 0.035) / 0.6;
            if step <= 0.0 || step >= 2.0 {
                return (0.0, 0.0);
            }
            let height = if step > 1.0 { 0.35 } else { 1.0 };
            (0.0, -7.0 * (step * std::f64::consts::PI).sin() * height)
        }
        MessageEffect::Shake => {
            let fade = (left / 0.5).min(1.0);
            let wave = (time * 52.0 + (index / 4) as f64 * 0.4).sin();
            (2.6 * fade * wave, 0.0)
        }
        MessageEffect::Jitter => {
            let fade = (left / 0.4).min(1.0);
            let frame = (time * 24.0) as u64;
            let seed = (index as u64).wrapping_mul(977);
            let mut dice = Dice::new(seed.wrapping_add(frame.wrapping_mul(131)));
            (dice.next(-1.5, 1.5) * fade, dice.next(-1.5, 1.5) * fade)
        }
        _ => (0.0, 0.0),
    }
}

/// The bubble of what you send goes from violet at the top of the window to blue at the bottom.
pub const MINE: [Color4f; 2] = [rgb(0.46, 0.32, 0.95), rgb(0.08, 0.45, 0.98)];

/// Numbers that look random and are the same in every run (SplitMix64).
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A number from `low` to `high`.
    pub fn next(&mut self, low: f64, high: f64) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        low + (high - low) * (mixed >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scale, degrees and opacity at every tenth of an effect, as `keyframesEndAtRest` of the Swift demo prints them.
    #[test]
    fn keyframes_are_those_of_swiftui() {
        let slam = [
            [3.2, -9.0, 0.0],
            [2.8925459, -7.5035419, 0.4111111],
            [2.1846535, -4.0580482, 0.8222222],
            [1.2152970, 0.6600590, 1.0],
            [0.9644949, 1.1322800, 1.0],
            [0.9994712, -0.1541998, 1.0],
            [1.0053926, -0.2725574, 1.0],
            [1.0014650, -0.0241781, 1.0],
            [0.9995360, 0.0528098, 1.0],
            [0.9996529, 0.0161595, 1.0],
            [0.9999832, -0.0078362, 1.0],
        ];
        let loud = [
            [0.4, 0.0, 1.0],
            [1.7128912, 0.0, 1.0],
            [1.9864339, 0.0, 1.0],
            [1.9099414, 1.125, 1.0],
            [1.9066847, -0.75, 1.0],
            [1.9034281, -1.25, 1.0],
            [1.9001714, -2.0, 1.0],
            [1.2881867, 0.0, 1.0],
            [1.0009499, 0.0, 1.0],
            [0.9904429, 0.0, 1.0],
            [0.9989427, 0.0, 1.0],
        ];
        let gentle = [
            [0.45, 0.0, 0.2],
            [0.4568419, 0.0, 0.2653282],
            [0.4762309, 0.0, 0.4655067],
            [0.4946270, 0.0, 0.7344933],
            [0.5003147, 0.0, 0.9346718],
            [0.5335622, 0.0, 1.0],
            [0.6244621, 0.0, 1.0],
            [0.7578354, 0.0, 1.0],
            [0.8883018, 0.0, 1.0],
            [0.9729729, 0.0, 1.0],
            [1.0, 0.0, 1.0],
        ];
        for (effect, length, values) in [
            (MessageEffect::Slam, 0.74, slam),
            (MessageEffect::Loud, 1.52, loud),
            (MessageEffect::Gentle, 1.8, gentle),
        ] {
            let timeline = keyframes(Some(effect), true);
            assert!((timeline.duration() - length).abs() < 1e-9);
            for (step, theirs) in values.into_iter().enumerate() {
                let ours = timeline.value(length * step as f64 / 10.0);
                for (ours, theirs) in ours.into_iter().zip(theirs) {
                    assert!(
                        (ours - theirs).abs() < 0.01,
                        "{effect:?} {step}: {ours} {theirs}"
                    );
                }
            }
        }
    }

    #[test]
    fn letters_come_back_to_their_place() {
        for effect in MessageEffect::TEXT {
            assert_eq!(letter_offset(3, effect, 0.0), (0.0, 0.0));
            assert_ne!(letter_offset(3, effect, 0.5), (0.0, 0.0));
            assert_eq!(letter_offset(3, effect, duration(effect)), (0.0, 0.0));
        }
    }

    #[test]
    fn the_nearest_bubbles_are_pushed_most() {
        let top = |distance| {
            let timeline = recoil(distance);
            (0..100)
                .map(|step| timeline.value(f64::from(step) / 100.0)[0])
                .fold(0.0, f64::min)
        };
        assert!(top(1) < -10.0 && top(1) < top(4) && top(4) < -4.0);
        assert!(recoil(2).value(5.0)[0].abs() < 0.2);
    }
}

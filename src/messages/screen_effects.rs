//! Balloons, confetti or fireworks over the whole conversation. Every picture depends only on the time and the size.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use bk::app::use_animation_timeline;
use bk::canvas::{Canvas as CanvasView, CanvasContext};
use bk::prelude::*;
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{
    BlendMode, Canvas, Color4f, Paint, PathBuilder, Point, RRect, Rect, TileMode, paint,
};

use super::landscape::TURN;
use super::motion::{Dice, duration};
use super::store::{Director, MessageEffect};
use crate::color_mix::mix;
use crate::ideas::picture::{line, opacity, radial, rgb, solid};

const COLORS: [Color4f; 6] = [
    rgb(1.0, 0.27, 0.36),
    rgb(1.0, 0.62, 0.16),
    rgb(1.0, 0.82, 0.24),
    rgb(0.22, 0.8, 0.5),
    rgb(0.2, 0.6, 1.0),
    rgb(0.62, 0.38, 1.0),
];
const WHITE: Color4f = rgb(1.0, 1.0, 1.0);
const BLACK: Color4f = rgb(0.0, 0.0, 0.0);
/// `Color.gray` in light and in dark differ by little; this is the light one.
const GRAY: Color4f = rgb(0.557, 0.557, 0.576);

/// Fills its place with an effect and tells the store when it is over.
#[derive(PartialEq)]
pub struct ScreenEffect {
    pub effect: MessageEffect,
    pub play: usize,
    pub director: Director,
}

impl Component for ScreenEffect {
    fn render(&self) -> impl IntoElement {
        let start = use_hook(Instant::now);
        let frame = use_hook(|| Rc::new(Cell::new(0u64)));
        let (effect, play, director) = (self.effect, self.play, self.director.clone());
        use_hook(move || {
            director.after(duration(effect), move |director| {
                director.change(|store| store.end_screen_effect(play));
            });
        });
        use_animation_timeline(true);
        frame.set(frame.get() + 1);
        rect().expanded().interactive(false).child(CanvasView::new(
            frame.get(),
            move |context: &mut CanvasContext| {
                let size = (f64::from(context.width), f64::from(context.height));
                draw(context.canvas, effect, size, start.elapsed().as_secs_f64());
            },
        ))
    }
}

/// The frame of `effect` after `time` seconds.
pub fn draw(canvas: &Canvas, effect: MessageEffect, size: (f64, f64), time: f64) {
    match effect {
        MessageEffect::Balloons => balloons(canvas, size, time),
        MessageEffect::Confetti => confetti(canvas, size, time),
        MessageEffect::Fireworks => fireworks(canvas, size, time),
        _ => {}
    }
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x as f32, y as f32)
}

fn balloons(canvas: &Canvas, (width, height): (f64, f64), time: f64) {
    for index in 0..20 {
        let mut dice = Dice::new(index as u64 + 11);
        let (across, delay) = (dice.next(0.04, 0.96), dice.next(0.0, 1.7));
        let (rise, radius) = (dice.next(3.0, 4.0), dice.next(24.0, 42.0));
        let phase = dice.next(0.0, TURN);
        let age = time - delay;
        if age <= 0.0 {
            continue;
        }
        let x = across * width + (age * 1.7 + phase).sin() * 13.0;
        let y = height + radius * 1.2 - age / rise * (height + radius * 5.0);
        let color = COLORS[index % COLORS.len()];
        let mut string = PathBuilder::new();
        string.move_to(point(x, y + radius * 1.18)).quad_to(
            point(x + (age * 2.6 + phase).sin() * 9.0, y + radius * 2.0),
            point(x - (age * 1.7 + phase - 0.9).sin() * 10.0, y + radius * 2.9),
        );
        canvas.draw_path(&string.detach(), &line(solid(opacity(GRAY, 0.55)), 1.0));
        let mut knot = PathBuilder::new();
        knot.move_to(point(x, y + radius * 1.1))
            .line_to(point(x - radius * 0.14, y + radius * 1.26))
            .line_to(point(x + radius * 0.14, y + radius * 1.26))
            .close();
        canvas.draw_path(&knot.detach(), &solid(color));
        let stops = [mix(color, WHITE, 0.62), color, mix(color, BLACK, 0.22)];
        let gradient = Gradient::new(
            Colors::new(&stops, Some(&[0.0, 0.55, 1.0]), TileMode::Clamp, None),
            Interpolation::default(),
        );
        let light = point(x - radius * 0.36, y - radius * 0.5);
        let mut paint = solid(color);
        paint.set_shader(shaders::radial_gradient(
            (light, (radius * 1.75) as f32),
            &gradient,
            None,
        ));
        let body = Rect::from_xywh(
            (x - radius) as f32,
            (y - radius * 1.14) as f32,
            (radius * 2.0) as f32,
            (radius * 2.28) as f32,
        );
        canvas.draw_oval(body, &paint);
    }
}

fn confetti(canvas: &Canvas, (width, height): (f64, f64), time: f64) {
    let fade = ((duration(MessageEffect::Confetti) - time) / 0.8).clamp(0.0, 1.0);
    let paper = RRect::new_rect_xy(Rect::from_xywh(-3.5, -5.5, 7.0, 11.0), 1.5, 1.5);
    let paints = COLORS.map(|color| solid(opacity(color, fade as f32)));
    for index in 0..220 {
        let mut dice = Dice::new(index as u64 + 501);
        let is_left = index % 2 == 0;
        let age = time - dice.next(0.0, 0.35);
        if age <= 0.0 {
            continue;
        }
        // Shot from the lower corners, slowed by the air, then it only falls.
        let sideways = dice.next(0.12, 1.25) * width * if is_left { 1.0 } else { -1.0 };
        let (up, fall) = (-dice.next(1.3, 3.1) * height, dice.next(90.0, 170.0));
        let slowing = (1.0 - (-2.1 * age).exp()) / 2.1;
        let corner = if is_left { 0.0 } else { width };
        let x = corner + sideways * slowing + (age * dice.next(2.0, 4.0)).sin() * 9.0;
        let y = height + fall * age + (up - fall) * slowing;
        let turn = dice.next(0.0, TURN) + age * dice.next(-3.0, 3.0);
        let flip = (age * dice.next(5.0, 11.0) + dice.next(0.0, TURN)).cos();
        canvas.save();
        canvas.translate(point(x, y));
        canvas.rotate(turn.to_degrees() as f32, None);
        canvas.scale((1.0, flip as f32));
        canvas.draw_rrect(paper, &paints[index % COLORS.len()]);
        canvas.restore();
    }
}

fn fireworks(canvas: &Canvas, (width, height): (f64, f64), time: f64) {
    let left = duration(MessageEffect::Fireworks) - time;
    let night = (time / 0.35).min(1.0) * (left / 0.6).clamp(0.0, 1.0);
    canvas.draw_rect(
        Rect::from_wh(width as f32, height as f32),
        &solid(opacity(BLACK, (0.72 * night) as f32)),
    );
    let glowing = |mut paint: Paint| {
        paint.set_blend_mode(BlendMode::Plus);
        paint
    };
    let stroke = |color: Color4f, width: f32| {
        let mut paint = glowing(line(solid(color), width));
        paint.set_stroke_cap(paint::Cap::Round);
        paint
    };
    for burst in 0..7 {
        let mut dice = Dice::new(burst as u64 + 77);
        let top = (
            dice.next(0.14, 0.86) * width,
            dice.next(0.16, 0.46) * height,
        );
        let age = time - 0.15 - burst as f64 * 0.58;
        if age <= 0.0 {
            continue;
        }
        let color = COLORS[burst * 5 % COLORS.len()];
        if age < 0.55 {
            // The rocket slows down on its way up.
            let rocket = |age: f64| {
                let step = 1.0 - age.max(0.0) / 0.55;
                point(top.0, top.1 + (height - top.1) * step * step)
            };
            canvas.draw_line(
                rocket(age - 0.09),
                rocket(age),
                &stroke(opacity(WHITE, 0.8), 2.0),
            );
            continue;
        }
        let life = age - 0.55;
        if life >= 1.9 {
            continue;
        }
        let flash = (1.0 - life / 0.22).max(0.0) as f32;
        if flash > 0.0 {
            let glow = [opacity(color, 0.8 * flash), opacity(color, 0.0)];
            let center = point(top.0, top.1);
            canvas.draw_circle(center, 90.0, &glowing(radial(glow, center, 0.0, 90.0)));
        }
        let fade = (1.0 - life / 1.9).powf(1.6) as f32;
        let sparks = [0.75, 0.15].map(|white| stroke(opacity(mix(color, WHITE, white), fade), 2.8));
        for spark in 0..84 {
            let (sine, cosine) = (f64::from(spark) * 2.399_963).sin_cos();
            let speed = dice.next(0.35, 1.0) * width.min(height) * 0.95;
            let place = |life: f64| {
                let slowing = (1.0 - (-2.6 * life.max(0.0)).exp()) / 2.6;
                point(
                    top.0 + cosine * speed * slowing,
                    top.1 + sine * speed * slowing + 46.0 * life * life,
                )
            };
            let paint = &sparks[usize::from(spark % 5 != 0)];
            canvas.draw_line(place(life - 0.07), place(life), paint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ideas::picture::{picture, write_png};

    #[test]
    fn every_effect_fills_the_window_and_leaves_it_empty() {
        std::fs::create_dir_all("build/art/messages").unwrap();
        for effect in MessageEffect::SCREEN {
            let covered = |time: f64| {
                let image = picture((320.0, 320.0), 1.0, |canvas| {
                    draw(canvas, effect, (640.0, 640.0), time);
                })
                .unwrap();
                write_png(&image, &format!("build/art/messages/{effect:?}-{time}.png"));
                let pixels = image.peek_pixels().unwrap();
                (0..320 * 320)
                    .filter(|at| pixels.get_color((at % 320, at / 320)).a() > 0)
                    .count()
            };
            assert!(covered(2.0) > 500, "{effect:?}");
            // Swift takes the last sparks away while they still glow.
            assert_eq!(covered(duration(effect) + 1.0), 0, "{effect:?}");
        }
    }
}

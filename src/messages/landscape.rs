//! A small landscape, drawn from a number. It has no file and fits any size of 3 by 2.

use std::cell::RefCell;
use std::collections::HashMap;

use skia_safe::{Canvas, Color4f, Image, PathBuilder, Rect};

use super::motion::Dice;
use crate::color_mix::mix;
use crate::ideas::picture::{circle, linear, opacity, picture, radial, rgb, rounded, solid};

const SKIES: [[Color4f; 3]; 5] = [
    [
        rgb(0.13, 0.12, 0.34),
        rgb(0.72, 0.3, 0.5),
        rgb(1.0, 0.72, 0.42),
    ],
    [
        rgb(0.2, 0.45, 0.75),
        rgb(0.55, 0.78, 0.9),
        rgb(1.0, 0.93, 0.75),
    ],
    [
        rgb(0.05, 0.22, 0.3),
        rgb(0.16, 0.52, 0.5),
        rgb(0.92, 0.86, 0.55),
    ],
    [
        rgb(0.3, 0.14, 0.42),
        rgb(0.9, 0.42, 0.5),
        rgb(1.0, 0.84, 0.62),
    ],
    [
        rgb(0.07, 0.1, 0.26),
        rgb(0.2, 0.32, 0.6),
        rgb(0.75, 0.7, 0.86),
    ],
];
const WHITE: Color4f = rgb(1.0, 1.0, 1.0);

/// A turn as Swift writes it, so that the dice fall alike.
pub const TURN: f64 = 628.0 / 100.0;

/// Draws landscape `number` from the origin to `width` and `height`.
pub fn draw(canvas: &Canvas, number: u64, width: f32, height: f32) {
    let sky = SKIES[number as usize % SKIES.len()];
    let mut dice = Dice::new(number + 31);
    let mut next = |low: f64, high: f64| dice.next(low, high) as f32;
    let shore = height * 0.66;
    let above = Rect::from_wh(width, shore);
    canvas.draw_rect(above, &linear(&sky, (0.0, 0.0), (0.0, shore)));
    let sun = (width * next(0.3, 0.7), shore * 0.8);
    let glow = [opacity(WHITE, 0.65), opacity(WHITE, 0.0)];
    canvas.draw_rect(above, &radial(glow, sun, 0.0, height * 0.5));
    let light = solid(rgb(1.0, 0.97, 0.88));
    circle(canvas, sun.0, sun.1, height * 0.085, &light);
    for layer in 0..3 {
        let phase = next(0.0, TURN);
        let rise = height * (0.2 - layer as f32 * 0.05);
        let mut hill = PathBuilder::new();
        hill.move_to((0.0, shore));
        for step in 0..=60 {
            let across = step as f32 / 60.0;
            let ridge = 0.55
                + 0.3 * (across * 5.0 + phase).sin()
                + 0.15 * (across * 13.0 + phase * 2.0).sin();
            hill.line_to((across * width, shore - rise * ridge));
        }
        hill.line_to((width, shore)).close();
        let color = mix(sky[0], sky[1], 0.55 - layer as f32 * 0.25);
        canvas.draw_path(&hill.detach(), &solid(color));
    }
    let water = [mix(sky[2], sky[1], 0.45), sky[0]];
    let below = Rect::new(0.0, shore, width, height);
    canvas.draw_rect(below, &linear(&water, (0.0, shore), (0.0, height)));
    for line in 0..16 {
        let down = line as f32 / 16.0;
        let half = width * (0.03 + 0.1 * down) * next(0.4, 1.2);
        let center = sun.0 + next(-0.02, 0.02) * width;
        let top = shore + (height - shore) * down + height * 0.01;
        let stroke = Rect::from_xywh(center - half, top, half * 2.0, height * 0.008);
        canvas.draw_path(
            &rounded(stroke, [height * 0.004; 4]),
            &solid(opacity(WHITE, 0.6 * (1.0 - down))),
        );
    }
}

/// The landscape as a picture of `scale` pixels a point, made once.
pub fn image(number: u64, size: (f32, f32), scale: f32) -> Option<Image> {
    type Key = (u64, [u32; 3]);
    thread_local!(static KNOWN: RefCell<HashMap<Key, Image>> = RefCell::default());
    let key = (number, [size.0, size.1, scale].map(f32::to_bits));
    if let Some(image) = KNOWN.with_borrow(|known| known.get(&key).cloned()) {
        return Some(image);
    }
    let image = picture(size, scale, |canvas| draw(canvas, number, size.0, size.1))?;
    KNOWN.with_borrow_mut(|known| known.insert(key, image.clone()));
    Some(image)
}

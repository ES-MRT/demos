//! One message of the conversation on a canvas: its bubble, its reaction, the effect it came with and the lines under it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

use bk::prelude::{ImageScale, Palette, Rgba, SymbolWeight};
use skia_safe::canvas::SaveLayerRec;
use skia_safe::{
    Canvas, Color4f, FilterMode, MipmapMode, Paint, Path, PathBuilder, PathOp, Point, Rect,
    SamplingOptions, image_filters,
};

use super::keyframes::{Curve, EASE_IN_OUT};
use super::landscape;
use super::motion::{Dice, MINE, letter_offset};
use super::phases::Phase;
use super::store::{MessageEffect, Reaction, Receipt};
use crate::color_mix::mix;
use crate::ideas::picture::{circle, line, linear, opacity, rgb, rounded, solid};
use crate::ideas::text_block::{Letter, TextBlock, TextLook};
use crate::symbols;

/// The room around a row in which its bubble may grow, turn and be pushed.
pub const MARGIN: f32 = 140.0;
pub const PICTURE: (f32, f32) = (240.0, 160.0);
/// Three dots: how long each takes its turn.
pub const DOTS: (usize, f64, Curve) = (3, 0.34, EASE_IN_OUT);
const RADIUS: f32 = 17.0;
const WHITE: Color4f = rgb(1.0, 1.0, 1.0);
/// `Color.pink`.
pub const PINK: Rgba = Rgba::rgb8(0xff, 0x2d, 0x55);

/// A text that is laid out, and its letters.
pub struct Words {
    pub block: TextBlock,
    letters: Vec<Letter>,
    paint: Paint,
}

/// `text` in the system's face, laid out once for as long as it is in use.
pub fn words(text: &str, size: f32, weight: i32, color: Color4f, width: f32) -> Option<Rc<Words>> {
    type Key = (String, [u32; 6], i32);
    thread_local!(static KNOWN: RefCell<HashMap<Key, Rc<Words>>> = RefCell::default());
    let parts = [size, color.r, color.g, color.b, color.a, width].map(f32::to_bits);
    let key = (text.to_owned(), parts, weight);
    if let Some(words) = KNOWN.with_borrow(|known| known.get(&key).cloned()) {
        return Some(words);
    }
    let mut block = TextLook::new(size, weight, color).block(text, width)?;
    let words = Rc::new(Words {
        letters: block.letters(),
        block,
        paint: solid(color),
    });
    KNOWN.with_borrow_mut(|known| {
        // A window that is dragged narrow asks for a new width at every step.
        if known.len() > 256 {
            known.clear();
        }
        known.insert(key, words.clone());
    });
    Some(words)
}

/// The colours of the conversation.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub label: Color4f,
    pub secondary: Color4f,
    pub tint: Color4f,
    pub ground: Color4f,
}

fn color4f(color: Rgba) -> Color4f {
    Color4f::new(color.r, color.g, color.b, color.a)
}

/// The label's colour as glass shows it, without the light that shines through elsewhere.
pub fn on_glass() -> Rgba {
    Rgba {
        a: 1.0,
        ..Palette::current().label
    }
}

impl Look {
    pub fn current() -> Self {
        let palette = Palette::current();
        Self {
            label: color4f(palette.label),
            secondary: color4f(palette.secondary_label),
            // The tint of a button's own colours stays in an inactive window.
            tint: color4f(Palette::system().accent),
            ground: color4f(palette.content_background),
        }
    }

    /// What is written in a bubble.
    pub fn ink(&self, is_mine: bool) -> Color4f {
        if is_mine { WHITE } else { self.label }
    }
}

/// The dust over a text in invisible ink: how much of the text shows, and the time.
#[derive(Clone, Copy)]
pub struct Ink {
    pub revealed: f32,
    pub time: f64,
}

pub enum Body {
    /// `None` while the picture is away, filling the window.
    Picture(Option<u64>),
    Words {
        /// The text, and how much of it has taken the place of the dots.
        text: Option<(Rc<Words>, f32)>,
        /// `None` stands still.
        dots: Option<Phase>,
        letters: Option<(MessageEffect, f64)>,
        ink: Option<Ink>,
    },
}

/// Everything that is seen of a message at one moment. Places are in points from the row's top left corner.
pub struct RowPainter {
    pub is_mine: bool,
    pub has_tail: bool,
    pub bubble: Rect,
    pub body: Body,
    /// Its scale, its degrees and its opacity, around the corner that points at who wrote it.
    pub pose: [f64; 3],
    /// The badge, and one that it replaces, with how much there is of each.
    pub badges: Vec<(Reaction, f32)>,
    /// Where the replay button is, and how much there is of it.
    pub replay: (f32, f32),
    pub receipt_top: f32,
    pub receipts: Vec<(Receipt, f32)>,
    /// How far a slam has pushed the row.
    pub push: f32,
    /// From 0, about to appear, to 1, there.
    pub arrival: f32,
    pub opacity: f32,
    /// The row's sides, without the margin of the conversation, and its height.
    pub sides: (f32, f32),
    pub height: f32,
    /// The top of the conversation in the window and its height, over which the colour of your bubbles runs.
    pub chat: (f32, f32),
    pub look: Look,
    /// Pixels a point.
    pub backing: f32,
}

trait Faded {
    /// The same colour with `alpha` of its opacity.
    fn faded(self, alpha: f32) -> Self;
}

impl Faded for Color4f {
    fn faded(self, alpha: f32) -> Self {
        opacity(self, self.a * alpha)
    }
}

/// Draws into a layer of `alpha`, blurred by `blur` points.
fn layered(canvas: &Canvas, alpha: f32, blur: f32, draw: impl FnOnce()) {
    if alpha >= 1.0 && blur <= 0.0 {
        return draw();
    }
    if alpha <= 0.0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_alpha_f(alpha.min(1.0));
    if blur > 0.0 {
        paint.set_image_filter(image_filters::blur((blur, blur), None, None, None));
    }
    canvas.save_layer(&SaveLayerRec::default().paint(&paint));
    draw();
    canvas.restore();
}

/// SwiftUI's `.blurReplace`: blurred, a little smaller and clear until `share` is 1.
fn blur_replaced(canvas: &Canvas, share: f32, alpha: f32, around: Point, draw: impl FnOnce()) {
    let away = (1.0 - share).clamp(0.0, 1.0);
    layered(canvas, share.min(1.0) * alpha, away * 6.0, || {
        canvas.save();
        scale_around(canvas, 1.0 - away * 0.2, around);
        draw();
        canvas.restore();
    });
}

fn scale_around(canvas: &Canvas, scale: f32, around: Point) {
    canvas.translate(around);
    canvas.scale((scale, scale));
    canvas.translate(-around);
}

/// A system symbol with its middle at `center`, and its width; a dot where the system has none.
pub fn draw_symbol(
    canvas: &Canvas,
    (name, points, weight): (&'static str, f32, SymbolWeight),
    center: Point,
    color: Color4f,
    backing: f32,
) -> f32 {
    let paint = solid(color);
    let Some(symbol) = symbols::drawn(name, points, weight, ImageScale::Medium, backing) else {
        circle(canvas, center.x, center.y, points * 0.3, &paint);
        return points;
    };
    let (width, height) = (symbol.width, symbol.height);
    let corner = center - Point::new(width / 2.0, height / 2.0);
    // On whole pixels the picture is as sharp as the system draws it.
    let snap = |place: f32| (place * backing).round() / backing;
    canvas.draw_image_rect_with_sampling_options(
        &symbol.image,
        None,
        Rect::from_xywh(snap(corner.x), snap(corner.y), width, height),
        SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
        &paint,
    );
    width
}

/// A rounded rectangle, with a tail at the lower corner of who wrote it.
fn bubble_path(rect: Rect, is_mine: bool, has_tail: bool) -> Path {
    let body = rounded(rect, [RADIUS.min(rect.height() / 2.0); 4]);
    if !has_tail {
        return body;
    }
    let at = |x: f32, y: f32| {
        let x = if is_mine {
            rect.right + x
        } else {
            rect.left - x
        };
        Point::new(x, rect.bottom + y)
    };
    let mut tail = PathBuilder::new();
    tail.move_to(at(0.0, -17.0))
        .quad_to(at(0.0, -4.0), at(6.0, 0.0))
        .quad_to(at(-4.0, 1.0), at(-13.0, -3.0))
        .close();
    body.op(&tail.detach(), PathOp::Union).unwrap_or(body)
}

/// Grains that each live a second and a half, somewhere else every time.
fn dust(canvas: &Canvas, (width, height): (f64, f64), time: f64, color: Color4f, backing: f32) {
    for index in 0..(width * height / 11.0) as u64 {
        let clock = time / 1.5 + index as f64 * 0.618034;
        let life = clock.fract();
        let seed = index.wrapping_mul(7919).wrapping_add(clock as u64);
        let mut dice = Dice::new(seed);
        let x = dice.next(3.0, (width - 3.0).max(4.0)) + life * dice.next(-5.0, 5.0);
        let y = dice.next(3.0, (height - 3.0).max(4.0)) + life * dice.next(-5.0, 5.0);
        let radius = dice.next(0.45, 0.95) as f32;
        // Skia's soft edge gives a grain of a pixel or two more ink than its area; measured against SwiftUI.
        let pixels = (radius * backing).powi(2);
        let area = pixels / (pixels + 0.22);
        let alpha = color.a * area * ((life * PI).sin() * 0.9) as f32;
        let paint = solid(opacity(color, alpha));
        circle(canvas, x as f32, y as f32, radius, &paint);
    }
}

impl RowPainter {
    /// Draws the row with its top left corner at the origin.
    pub fn draw(&self, canvas: &Canvas) {
        let away = 1.0 - self.arrival;
        let (scale, drop, side) = if self.is_mine {
            (0.75, 54.0, self.sides.1)
        } else {
            (0.3, 8.0, self.sides.0)
        };
        let alpha = self.opacity * self.arrival.clamp(0.0, 1.0);
        canvas.save();
        canvas.translate((0.0, self.push + drop * away));
        let corner = Point::new(side, self.height);
        scale_around(canvas, 1.0 - (1.0 - scale) * away, corner);
        self.draw_bubble(canvas, alpha);
        self.draw_lines(canvas, alpha);
        canvas.restore();
    }

    // As SwiftUI's `.opacity`, `alpha` goes to each part: the bubble shows through its faded text.
    fn draw_bubble(&self, canvas: &Canvas, alpha: f32) {
        let bubble = self.bubble;
        let [scale, degrees, opacity] = self.pose.map(|value| value as f32);
        let corner = Point::new(
            if self.is_mine {
                bubble.right
            } else {
                bubble.left
            },
            bubble.bottom,
        );
        let window = canvas.local_to_device_as_3x3();
        let top = self.chat.0 - window.map_point((0.0, 0.0)).y / self.backing;
        let alpha = alpha * opacity.clamp(0.0, 1.0);
        canvas.save();
        canvas.rotate(degrees, Some(corner));
        scale_around(canvas, scale, corner);
        match &self.body {
            Body::Picture(number) => self.draw_picture(canvas, *number, alpha),
            Body::Words { .. } => self.draw_words(canvas, top, alpha),
        }
        self.draw_badges(canvas, alpha);
        canvas.restore();
    }

    fn draw_picture(&self, canvas: &Canvas, number: Option<u64>, alpha: f32) {
        let mut paint = Paint::default();
        paint.set_alpha_f(alpha);
        let picture =
            number.and_then(|number| landscape::image(number, PICTURE, self.backing.max(1.0)));
        let Some(picture) = picture else { return };
        canvas.save();
        canvas.clip_path(&rounded(self.bubble, [16.0; 4]), None, true);
        canvas.draw_image_rect_with_sampling_options(
            &picture,
            None,
            self.bubble,
            SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
            &paint,
        );
        canvas.restore();
    }

    fn draw_words(&self, canvas: &Canvas, chat_top: f32, alpha: f32) {
        let Body::Words {
            text,
            dots,
            letters,
            ink,
        } = &self.body
        else {
            return;
        };
        let bubble = self.bubble;
        let path = bubble_path(bubble, self.is_mine, self.has_tail);
        let color = self.look.ink(self.is_mine);
        let mut fill = if self.is_mine {
            // SwiftUI mixes the colours of a gradient so that the steps look even.
            let steps =
                std::array::from_fn::<_, 9, _>(|step| mix(MINE[0], MINE[1], step as f32 / 8.0));
            linear(&steps, (0.0, chat_top), (0.0, chat_top + self.chat.1))
        } else {
            solid(opacity(self.look.label, self.look.label.a * 0.09))
        };
        fill.set_alpha_f(fill.alpha_f() * alpha);
        canvas.draw_path(&path, &fill);
        canvas.save();
        // A text that has its place needs no edge.
        let written = text.as_ref().map_or(0.0, |(_, share)| *share);
        if written < 1.0 {
            canvas.clip_path(&path, None, true);
            let middle = Point::new(bubble.left + 31.0, bubble.center_y());
            blur_replaced(canvas, 1.0 - written, alpha, middle, || {
                draw_dots(canvas, middle, *dots, color);
            });
        }
        if let Some((words, share)) = text {
            let (width, height) = (words.block.width + 26.0, words.block.height + 16.0);
            let corner = Point::new(bubble.left, bubble.center_y() - height / 2.0);
            let middle = corner + Point::new(width / 2.0, height / 2.0);
            blur_replaced(canvas, *share, alpha, middle, || {
                canvas.save();
                canvas.translate(corner);
                let hidden = ink.map_or(0.0, |ink| 1.0 - ink.revealed);
                layered(canvas, 1.0 - hidden, hidden * 7.0, || {
                    words.draw(canvas, Point::new(13.0, 8.0), *letters);
                });
                if let Some(ink) = ink.filter(|_| hidden > 0.0) {
                    let size = (f64::from(width), f64::from(height));
                    layered(canvas, hidden, 0.0, || {
                        let center = Point::new(width / 2.0, height / 2.0);
                        scale_around(canvas, 1.0 + 0.12 * ink.revealed, center);
                        dust(canvas, size, ink.time, color, self.backing);
                    });
                }
                canvas.restore();
            });
        }
        canvas.restore();
    }

    fn draw_badges(&self, canvas: &Canvas, alpha: f32) {
        let bubble = self.bubble;
        // Its frame is 26 wide and 15 points out of the corner.
        let x = if self.is_mine {
            bubble.left - 2.0
        } else {
            bubble.right + 2.0
        };
        let center = Point::new(x, bubble.top - 2.0);
        for (reaction, share) in &self.badges {
            let alpha = alpha * share.clamp(0.0, 1.0);
            canvas.save();
            scale_around(canvas, 0.1 + 0.9 * share, center);
            let ground = solid(rgb(0.42, 0.42, 0.47).faded(alpha));
            circle(canvas, center.x, center.y, 13.0, &ground);
            let border = line(solid(self.look.ground.faded(alpha)), 2.0);
            circle(canvas, center.x, center.y, 12.0, &border);
            let color = match reaction {
                Reaction::Heart => color4f(PINK),
                _ => WHITE,
            };
            let symbol = (reaction.symbol(), 11.0, SymbolWeight::Bold);
            draw_symbol(canvas, symbol, center, color.faded(alpha), self.backing);
            canvas.restore();
        }
    }

    /// The button that plays the effect again, and whether you were read.
    fn draw_lines(&self, canvas: &Canvas, alpha: f32) {
        let (top, share) = self.replay;
        if share > 0.0
            && let Some(title) = words("Replay", 10.0, 500, self.look.tint, f32::INFINITY)
        {
            layered(canvas, share * alpha, 0.0, || {
                let left = if self.is_mine {
                    self.bubble.right - REPLAY.0
                } else {
                    self.bubble.left
                };
                let symbol = ("arrow.counterclockwise", 10.0, SymbolWeight::Medium);
                let middle = Point::new(left + 5.5, top + REPLAY.1 / 2.0);
                draw_symbol(canvas, symbol, middle, self.look.tint, self.backing);
                let left = left + REPLAY.0 - title.block.width;
                title.block.draw(canvas, (left, top));
            });
        }
        for (receipt, share) in &self.receipts {
            let title = words(
                receipt.title(),
                10.0,
                500,
                self.look.secondary,
                f32::INFINITY,
            );
            let Some(title) = title else { continue };
            let left = self.bubble.right - title.block.width;
            let half = Point::new(title.block.width / 2.0, title.block.height / 2.0);
            let corner = Point::new(left, self.receipt_top);
            blur_replaced(canvas, *share, alpha, corner + half, || {
                title.block.draw(canvas, corner);
            });
        }
    }
}

/// The size of the replay button.
pub const REPLAY: (f32, f32) = (53.0, 13.0);

/// Three dots of 8 points, 5 apart, around `middle`.
fn draw_dots(canvas: &Canvas, middle: Point, phase: Option<Phase>, color: Color4f) {
    for index in 0..3 {
        let of = |active: f64, resting: f64| {
            phase.map_or(resting, |phase| {
                phase.mix(|turn| if turn == index { active } else { resting })
            }) as f32
        };
        let paint = solid(opacity(color, color.a * of(0.75, 0.32)));
        let x = middle.x + (index as f32 - 1.0) * 13.0;
        circle(canvas, x, middle.y, 4.0 * of(1.2, 0.95), &paint);
    }
}

impl Words {
    /// The text with its top left corner at `at`, each letter where its effect has it.
    fn draw(&self, canvas: &Canvas, at: Point, effect: Option<(MessageEffect, f64)>) {
        let Some((effect, time)) =
            effect.filter(|(effect, _)| MessageEffect::TEXT.contains(effect))
        else {
            return self.block.draw(canvas, at);
        };
        for (index, letter) in self.letters.iter().enumerate() {
            let (x, y) = letter_offset(index, effect, time);
            let place = letter.at + Point::new(x as f32, y as f32);
            canvas.draw_glyphs_at(&[letter.glyph], &[place][..], at, &letter.font, &self.paint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ideas::picture::{picture, write_png};

    fn look() -> Look {
        Look {
            label: Color4f::new(0.0, 0.0, 0.0, 0.85),
            secondary: Color4f::new(0.0, 0.0, 0.0, 0.5),
            tint: rgb(0.0, 0.48, 1.0),
            ground: WHITE,
        }
    }

    fn row(text: &str, body: impl FnOnce(Rc<Words>) -> Body) -> RowPainter {
        let words = words(text, 14.0, 400, WHITE, 394.0).unwrap();
        let (width, height) = (words.block.width + 26.0, words.block.height + 16.0);
        RowPainter {
            is_mine: true,
            has_tail: true,
            bubble: Rect::from_xywh(380.0 - width, 10.0, width, height),
            body: body(words),
            pose: super::super::motion::REST,
            badges: vec![],
            replay: (10.0 + height + 3.0, 1.0),
            receipt_top: 10.0 + height + 19.0,
            receipts: vec![(Receipt::Read, 1.0)],
            push: 0.0,
            arrival: 1.0,
            opacity: 1.0,
            sides: (20.0, 380.0),
            height: 10.0 + height + 32.0,
            chat: (0.0, 100.0),
            look: look(),
            backing: 2.0,
        }
    }

    fn drawn(name: &str, row: &RowPainter) -> skia_safe::Image {
        let image = picture((400.0, 100.0), 2.0, |canvas| {
            canvas.clear(WHITE);
            row.draw(canvas);
        })
        .unwrap();
        std::fs::create_dir_all("build/art/messages").unwrap();
        write_png(&image, &format!("build/art/messages/{name}.png"));
        image
    }

    /// How many pixels differ.
    fn difference(one: &skia_safe::Image, other: &skia_safe::Image) -> usize {
        let (one, other) = (one.peek_pixels().unwrap(), other.peek_pixels().unwrap());
        (0..800 * 200)
            .filter(|at| {
                let place = (at % 800, at / 800);
                let (a, b) = (one.get_color(place), other.get_color(place));
                a.r().abs_diff(b.r()) > 24 || a.g().abs_diff(b.g()) > 24
            })
            .count()
    }

    #[test]
    fn letters_drawn_one_by_one_are_the_text() {
        let text = "Four coffees, 4 °C and Ωmega 🙂.";
        let draw = |name: &str, letters| {
            let row = row(text, |words| Body::Words {
                text: Some((words, 1.0)),
                dots: None,
                letters,
                ink: None,
            });
            drawn(name, &row)
        };
        let rest = draw("letters-rest", None);
        let start = draw("letters-start", Some((MessageEffect::Jitter, 0.0)));
        assert!(
            difference(&rest, &start) < 40,
            "{}",
            difference(&rest, &start)
        );
        let moved = draw("letters-moved", Some((MessageEffect::Ripple, 0.4)));
        assert!(difference(&rest, &moved) > 300);
    }

    #[test]
    fn ink_hides_the_text_until_it_is_revealed() {
        let draw = |name: &str, ink| {
            let row = row("The key is under the blue pot.", |words| Body::Words {
                text: Some((words, 1.0)),
                dots: None,
                letters: None,
                ink,
            });
            drawn(name, &row)
        };
        let plain = draw("ink-none", None);
        let ink = |revealed| {
            Some(Ink {
                revealed,
                time: 12.3,
            })
        };
        assert!(difference(&plain, &draw("ink-hidden", ink(0.0))) > 300);
        draw("ink-half", ink(0.5));
        assert_eq!(difference(&plain, &draw("ink-shown", ink(1.0))), 0);
    }

    #[test]
    fn a_tail_leaves_the_rounded_rectangle() {
        let rect = Rect::from_xywh(20.0, 0.0, 100.0, 33.0);
        let bounds = |is_mine| bubble_path(rect, is_mine, true).compute_tight_bounds();
        assert!((bounds(true).right - 126.0).abs() < 0.1 && bounds(true).left >= 19.9);
        assert!((bounds(false).left - 14.0).abs() < 0.1 && bounds(false).right <= 120.1);
        let plain = bubble_path(rect, true, false).compute_tight_bounds();
        assert!((plain.right - 120.0).abs() < 0.1);
    }
}

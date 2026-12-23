//! The messages of the Dust page and the pictures of their bubbles. The list shows the same picture that the dust is
//! made of, so the one can take the place of the other unseen.

use bk::canvas::{ResolvedText, SystemFont};
use bk::prelude::*;
use skia_safe::{Canvas, Color4f, Image, Paint, PathBuilder, Rect};

use super::picture::{
    capsule, circle, linear, opacity, picture, radial, rgb, rgba, rounded, solid,
};

pub enum Content {
    Text(&'static str),
    Picture(&'static str),
    Voice { seconds: u32 },
}

pub struct Message {
    pub is_mine: bool,
    pub content: Content,
}

const fn message(is_mine: bool, content: Content) -> Message {
    Message { is_mine, content }
}

/// The whole chat. A message's number is its place here.
pub const MESSAGES: [Message; 7] = [
    message(false, Content::Text("Morning! Did the tent dry out?")),
    message(
        true,
        Content::Text("Mostly. It smells like a wet dog, but a happy one."),
    ),
    message(false, Content::Picture("The view from the ridge")),
    message(
        true,
        Content::Text("That light is unreal. I should have got up with you."),
    ),
    message(false, Content::Voice { seconds: 14 }),
    message(
        true,
        Content::Text("Ha! Next time I bring the good coffee and you bring the map."),
    ),
    message(
        false,
        Content::Text("Deal. The map is the one thing I did not lose."),
    ),
];

impl Message {
    /// What a screen reader says.
    pub fn summary(&self) -> String {
        let who = if self.is_mine { "You" } else { "Robin" };
        match self.content {
            Content::Text(text) => format!("{who}: {text}"),
            Content::Picture(caption) => format!("{who}: Picture. {caption}"),
            Content::Voice { seconds } => format!("{who}: Voice message, {seconds} seconds"),
        }
    }
}

pub const RADIUS: f32 = 18.0;

/// How bubbles are drawn now: a change of any of these asks for new pictures.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    /// The width a bubble may take.
    pub room: f32,
    pub scale: f32,
    pub is_dark: bool,
}

/// A bubble and its size in points, always whole pixels.
#[derive(Clone)]
pub struct Bubble {
    pub image: Image,
    pub width: f32,
    pub height: f32,
}

/// `None` only when there is no font or no memory for the picture.
pub fn bubble(message: &Message, look: Look) -> Option<Bubble> {
    let ink = match (message.is_mine, look.is_dark) {
        (true, _) => rgb(1.0, 1.0, 1.0),
        (false, true) => opacity(rgb(1.0, 1.0, 1.0), 0.85),
        (false, false) => opacity(rgb(0.0, 0.0, 0.0), 0.85),
    };
    let resolve = |font: SystemFont, text: &str, width: f32| {
        let mut text = font.resolve(text, width);
        text.width = text.width.ceil();
        text
    };
    let title = |text: &str| resolve(SystemFont::new(15.0), text, look.room - 28.0);
    let write = |canvas: &Canvas, text: &ResolvedText, at: (f32, f32)| {
        text.draw(canvas, at, &solid(ink));
    };
    let make = |width: f32, height: f32, draw: &dyn Fn(&Canvas)| {
        let whole = |length: f32| (length * look.scale).ceil() / look.scale;
        let (width, height) = (whole(width), whole(height));
        let image = picture((width, height), look.scale, |canvas| {
            let shape = rounded(Rect::from_wh(width, height), [RADIUS; 4]);
            canvas.draw_path(&shape, &fill(message.is_mine, look.is_dark, height));
            canvas.clip_path(&shape, None, true);
            draw(canvas);
        })?;
        Some(Bubble {
            image,
            width,
            height,
        })
    };
    match message.content {
        Content::Text(text) => {
            let text = title(text);
            make(text.width + 28.0, text.height + 18.0, &|canvas| {
                write(canvas, &text, (14.0, 9.0));
            })
        }
        Content::Picture(caption) => {
            let width = look.room.min(330.0);
            let caption = title(caption);
            let whole = width.max(caption.width + 28.0);
            make(whole, 190.0 + caption.height + 18.0, &|canvas| {
                canvas.save();
                canvas.clip_rect(Rect::from_wh(width, 190.0), None, true);
                ridge(canvas, width, 190.0);
                canvas.restore();
                write(canvas, &caption, (14.0, 199.0));
            })
        }
        Content::Voice { seconds } => {
            let pink = match look.is_dark {
                true => rgb(1.0, 0.216, 0.373),
                false => rgb(1.0, 0.176, 0.333),
            };
            let time = format!("{}:{:02}", seconds / 60, seconds % 60);
            let callout = SystemFont::new(12.0).monospaced_digit();
            let time = resolve(callout, &time, f32::INFINITY);
            let wave = Symbol::Named("waveform.circle.fill");
            let wave = bk::symbol::Image::system(wave)
                .font_size(30.0)
                .resolve(look.scale)?;
            let bars = 30.0 * 3.0 + 29.0 * 2.5;
            // SwiftUI gives the symbol one more point behind it.
            let across = wave.width + 1.0;
            let width = 12.0 + across + 10.0 + bars + 10.0 + time.width + 12.0;
            let height = wave.height.max(25.0) + 18.0;
            make(width, height, &|canvas| {
                let middle = height / 2.0;
                wave.draw(canvas, (12.0 + wave.width / 2.0, middle), rgba(pink));
                for bar in 0..30 {
                    let at = bar as f32;
                    let tall = 5.0 + 20.0 * ((at * 0.55).sin() * (at * 1.7).cos()).abs();
                    let left = 12.0 + across + 10.0 + at * 5.5;
                    let shape = capsule(Rect::from_xywh(left, middle - tall / 2.0, 3.0, tall));
                    let played = if bar < 11 { 1.0 } else { 0.35 };
                    canvas.draw_path(&shape, &solid(opacity(pink, played)));
                }
                let top = ((height - time.height) / 2.0).ceil();
                write(canvas, &time, (width - 12.0 - time.width, top));
            })
        }
    }
}

fn fill(is_mine: bool, is_dark: bool, height: f32) -> Paint {
    const MINE: [Color4f; 2] = [rgb(0.16, 0.50, 0.98), rgb(0.32, 0.36, 0.92)];
    match (is_mine, is_dark) {
        (true, _) => linear(&MINE, (0.0, 0.0), (0.0, height)),
        (false, true) => solid(rgb(0.23, 0.23, 0.23)),
        (false, false) => solid(rgb(1.0, 1.0, 1.0)),
    }
}

/// A morning in the mountains.
fn ridge(canvas: &Canvas, width: f32, height: f32) {
    const SKY: [Color4f; 3] = [
        rgb(0.27, 0.36, 0.72),
        rgb(0.96, 0.58, 0.52),
        rgb(1.0, 0.82, 0.52),
    ];
    /// The foot, the height, the pace and the colour of each row of hills.
    const HILLS: [(f32, f32, f32, Color4f); 3] = [
        (0.62, 0.16, 5.1, rgb(0.80, 0.42, 0.55)),
        (0.74, 0.14, 7.3, rgb(0.50, 0.26, 0.52)),
        (0.88, 0.12, 9.7, rgb(0.22, 0.14, 0.36)),
    ];
    canvas.draw_paint(&linear(&SKY, (0.0, 0.0), (0.0, height * 0.75)));
    let sun = (width * 0.68, height * 0.44);
    let glow = rgb(1.0, 0.95, 0.75);
    canvas.draw_paint(&radial(
        [opacity(glow, 0.9), opacity(glow, 0.0)],
        sun,
        0.0,
        height * 0.6,
    ));
    circle(canvas, sun.0, sun.1, 17.0, &solid(rgb(1.0, 0.97, 0.86)));
    for (base, tall, pace, color) in HILLS {
        let mut path = PathBuilder::new();
        path.move_to((0.0, height));
        for step in 0..=((width + 3.0) / 3.0) as i32 {
            let x = step as f32 * 3.0;
            let t = x / width * pace;
            let rise = 0.55 * t.sin() + 0.3 * (t * 2.3 + pace).sin() + 0.15 * (t * 6.1).sin();
            path.line_to((x, height * (base - tall * rise)));
        }
        path.line_to((width + 3.0, height));
        canvas.draw_path(&path.detach(), &solid(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bubble_fits_the_room_and_is_whole_pixels() {
        for (room, scale) in [(564.0, 1.0), (240.0, 2.0)] {
            for message in &MESSAGES {
                let look = Look {
                    room,
                    scale,
                    is_dark: false,
                };
                let bubble = bubble(message, look).unwrap();
                let is_voice = matches!(message.content, Content::Voice { .. });
                assert!(bubble.width <= room || is_voice);
                let pixels = (bubble.image.width() as f32, bubble.image.height() as f32);
                assert_eq!((bubble.width * scale, bubble.height * scale), pixels);
            }
        }
    }

    #[test]
    fn a_screen_reader_hears_who_wrote_what() {
        assert_eq!(
            MESSAGES[2].summary(),
            "Robin: Picture. The view from the ridge"
        );
        assert_eq!(MESSAGES[4].summary(), "Robin: Voice message, 14 seconds");
    }
}

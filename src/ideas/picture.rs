//! What the card and the stickers share: drawing with SwiftUI's shapes, fonts and gradients, pictures made of it, and
//! numbers on SwiftUI's springs.

use std::cell::RefCell;
use std::collections::HashMap;

use skia_safe::canvas::SrcRectConstraint;
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::font_style::{Slant, Weight, Width};
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::textlayout::{
    FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextStyle, TypefaceFontProvider,
};
use skia_safe::{
    Canvas, Color4f, FilterMode, FontArguments, FontMgr, FontStyle, FourByteTag, Image, Matrix,
    Paint, Path, PathBuilder, Point, Rect, SamplingOptions, Shader, TileMode, paint, surfaces,
};

use crate::gpu::raw_sampler;

/// An sRGB colour from 0 to 1.
pub const fn rgb(red: f32, green: f32, blue: f32) -> Color4f {
    Color4f::new(red, green, blue, 1.0)
}

pub const fn opacity(color: Color4f, alpha: f32) -> Color4f {
    Color4f::new(color.r, color.g, color.b, alpha)
}

pub fn rgba(Color4f { r, g, b, a }: Color4f) -> ctdesign::Rgba {
    ctdesign::Rgba { r, g, b, a }
}

pub fn solid(color: Color4f) -> Paint {
    let mut paint = Paint::new(color, None);
    paint.set_anti_alias(true);
    paint
}

/// SwiftUI's `LinearGradient` in points.
pub fn linear(colors: &[Color4f], from: impl Into<Point>, to: impl Into<Point>) -> Paint {
    let gradient = Gradient::new(
        Colors::new_evenly_spaced(colors, TileMode::Clamp, None),
        Interpolation::default(),
    );
    shaded(shaders::linear_gradient(
        (from.into(), to.into()),
        &gradient,
        None,
    ))
}

/// SwiftUI's `RadialGradient` of two colours; `from` and `to` are its radii.
pub fn radial(colors: [Color4f; 2], center: impl Into<Point>, from: f32, to: f32) -> Paint {
    let places = [from / to, 1.0];
    let gradient = Gradient::new(
        Colors::new(&colors, Some(&places), TileMode::Clamp, None),
        Interpolation::default(),
    );
    shaded(shaders::radial_gradient((center, to), &gradient, None))
}

fn shaded(shader: Option<Shader>) -> Paint {
    let mut paint = solid(rgb(0.0, 0.0, 0.0));
    paint.set_shader(shader);
    paint
}

/// The same paint as a line of `width`.
pub fn line(mut paint: Paint, width: f32) -> Paint {
    paint
        .set_style(paint::Style::Stroke)
        .set_stroke_width(width);
    paint
}

/// The same line in dashes: how much is drawn, how much is left out.
pub fn dashed(mut paint: Paint, on: f32, off: f32) -> Paint {
    paint.set_path_effect(skia_safe::dash_path_effect::new(&[on, off], 0.0));
    paint
}

/// A rectangle by its middle and size.
pub fn centered(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x - width / 2.0, y - height / 2.0, width, height)
}

pub fn circle(canvas: &Canvas, x: f32, y: f32, radius: f32, paint: &Paint) {
    canvas.draw_circle((x, y), radius, paint);
}

/// SwiftUI's rounded rectangle with continuous corners. The radii go clockwise from the top left.
pub fn rounded(rect: Rect, radii: [f32; 4]) -> Path {
    let (width, height) = (rect.width(), rect.height());
    let [mut tl, mut tr, mut br, mut bl] = radii.map(|radius| radius.min(width.min(height) / 2.0));
    if radii[0] + radii[3] > height {
        (tl, bl) = share(radii[0], radii[3], height, width);
        (tr, br) = share(radii[1], radii[2], height, width);
    }
    // At each corner: its place, the way in, the way out, the radius and the room along both.
    let room = |radius: f32, other: f32, side: f32| radius + (side - radius - other) / 2.0;
    let corners = [
        (
            (rect.left, rect.top),
            (0.0, 1.0),
            (1.0, 0.0),
            tl,
            room(tl, bl, height),
            room(tl, tr, width),
        ),
        (
            (rect.right, rect.top),
            (-1.0, 0.0),
            (0.0, 1.0),
            tr,
            room(tr, tl, width),
            room(tr, br, height),
        ),
        (
            (rect.right, rect.bottom),
            (0.0, -1.0),
            (-1.0, 0.0),
            br,
            room(br, tr, height),
            room(br, bl, width),
        ),
        (
            (rect.left, rect.bottom),
            (1.0, 0.0),
            (0.0, -1.0),
            bl,
            room(bl, br, width),
            room(bl, tl, height),
        ),
    ];
    let mut path = PathBuilder::new();
    for (index, (place, before, after, radius, room_before, room_after)) in
        corners.into_iter().enumerate()
    {
        let at = |a: f32, b: f32| {
            Point::new(
                place.0 + (before.0 * a + after.0 * b) * radius,
                place.1 + (before.1 * a + after.1 * b) * radius,
            )
        };
        // A curve starts 1.53 radii before the corner, or nearer when the side is short.
        let reach = |room: f32| {
            let part = ((room / radius.max(0.001) - 1.0) / 0.52866).clamp(0.0, 1.0);
            [(1.0, 1.52866), (0.96, 1.08849), (0.82, 0.868407)]
                .map(|(short, long)| short + (long - short) * part)
        };
        let (enter, leave) = (reach(room_before), reach(room_after));
        if index == 0 {
            path.move_to(at(enter[0], 0.0));
        } else {
            path.line_to(at(enter[0], 0.0));
        }
        path.cubic_to(
            at(enter[1], 0.0),
            at(enter[2], 0.0),
            at(0.631494, 0.0749114),
        )
        .cubic_to(
            at(0.372824, 0.16906),
            at(0.16906, 0.372824),
            at(0.0749114, 0.631494),
        )
        .cubic_to(at(0.0, leave[2]), at(0.0, leave[1]), at(0.0, leave[0]));
    }
    path.close().detach()
}

/// Two radii on one side that is too short for them: the larger gives way.
fn share(top: f32, bottom: f32, height: f32, width: f32) -> (f32, f32) {
    let (top, bottom) = (top.min(width / 2.0), bottom.min(width / 2.0));
    if top + bottom <= height {
        (top, bottom)
    } else if top > bottom {
        (
            (height - bottom).max(height / 2.0),
            bottom.min(height / 2.0),
        )
    } else {
        (top.min(height / 2.0), (height - top).max(height / 2.0))
    }
}

pub fn capsule(rect: Rect) -> Path {
    rounded(rect, [rect.width().min(rect.height()) / 2.0; 4])
}

/// `Font.Design`: the system's own faces, by the names that CoreText gives them.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Design {
    Default,
    Serif,
    Rounded,
}

type Look = (Design, u32, i32, bool);

thread_local! {
    // Making one asks the font service of macOS for every family and waits for the answer.
    static SYSTEM: FontMgr = FontMgr::default();
    static FONTS: RefCell<HashMap<Look, FontCollection>> = RefCell::new(HashMap::new());
}

/// A line of text as SwiftUI sets it.
pub struct Line {
    pub design: Design,
    pub size: f32,
    pub weight: i32,
    pub is_italic: bool,
    /// `.tracking` plus the system's own at this size, which CoreText adds and Skia does not.
    pub tracking: f32,
}

impl Line {
    fn style(&self) -> FontStyle {
        let slant = if self.is_italic {
            Slant::Italic
        } else {
            Slant::Upright
        };
        FontStyle::new(Weight::from(self.weight), Width::NORMAL, slant)
    }

    fn load(&self) -> Option<FontCollection> {
        let (own, common) = match self.design {
            Design::Default => (".AppleSystemUIFont", "sans-serif"),
            Design::Serif => (".AppleSystemUIFontSerif", "serif"),
            Design::Rounded => (".AppleSystemUIFontRounded", "sans-serif"),
        };
        let style = self.style();
        let system = SYSTEM.with(FontMgr::clone);
        let face = [own, common]
            .iter()
            .find_map(|name| system.match_family_style(name, style))
            .or_else(|| system.legacy_make_typeface(None, style))?;
        // Skia keeps the face at one optical size. CoreText sets it to the size of the text.
        let optical = [Coordinate {
            axis: FourByteTag::from_chars('o', 'p', 's', 'z'),
            value: self.size,
        }];
        let arguments = FontArguments::new().set_variation_design_position(VariationPosition {
            coordinates: &optical,
        });
        let has_sizes = face
            .variation_design_parameters()
            .is_some_and(|axes| axes.iter().any(|axis| axis.tag == optical[0].axis));
        let face = match face.clone_with_arguments(&arguments) {
            Some(sized) if has_sizes => sized,
            _ => face,
        };
        let mut faces = TypefaceFontProvider::new();
        faces.register_typeface(face, Some("line"));
        let mut fonts = FontCollection::new();
        fonts.set_asset_font_manager(Some(faces.into()));
        fonts.set_default_font_manager(system, None);
        Some(fonts)
    }

    /// The same fonts every time: Skia keeps the letters of a typeface it has seen, and a title is drawn in each frame.
    fn fonts(&self) -> Option<FontCollection> {
        let look = (
            self.design,
            self.size.to_bits(),
            self.weight,
            self.is_italic,
        );
        FONTS.with_borrow_mut(|known| {
            if !known.contains_key(&look) {
                // A window that is dragged narrow asks for a new size at every step.
                if known.len() > 32 {
                    known.clear();
                }
                known.insert(look, self.load()?);
            }
            known.get(&look).cloned()
        })
    }

    fn paragraph(&self, text: &str, paint: &Paint) -> Option<Paragraph> {
        let fonts = self.fonts()?;
        let mut look = TextStyle::new();
        look.set_font_families(&["line"])
            .set_font_style(self.style())
            .set_font_size(self.size)
            .set_letter_spacing(self.tracking)
            .set_foreground_paint(paint);
        let mut builder = ParagraphBuilder::new(&ParagraphStyle::new(), fonts);
        builder.push_style(&look).add_text(text);
        let mut paragraph = builder.build();
        paragraph.layout(f32::INFINITY);
        Some(paragraph)
    }

    /// The tracking after the last letter counts, as in SwiftUI.
    pub fn width(&self, text: &str) -> f32 {
        self.paragraph(text, &Paint::default())
            .map_or(0.0, |paragraph| paragraph.max_intrinsic_width())
    }

    pub fn draw(&self, canvas: &Canvas, text: &str, x: f32, baseline: f32, paint: &Paint) {
        self.place(canvas, text, x, 0.0, baseline, paint);
    }

    pub fn draw_centered(
        &self,
        canvas: &Canvas,
        text: &str,
        x: f32,
        baseline: f32,
        color: Color4f,
    ) {
        self.place(canvas, text, x, 0.5, baseline, &solid(color));
    }

    fn place(
        &self,
        canvas: &Canvas,
        text: &str,
        x: f32,
        anchor: f32,
        baseline: f32,
        paint: &Paint,
    ) {
        if let Some(paragraph) = self.paragraph(text, paint) {
            // Skia puts half of the tracking before a letter, SwiftUI all of it behind.
            let left = x - paragraph.max_intrinsic_width() * anchor - self.tracking / 2.0;
            paragraph.paint(canvas, (left, baseline - paragraph.alphabetic_baseline()));
        }
    }
}

/// What `draw` draws in points, as a picture of `scale` pixels a point.
pub fn picture(size: (f32, f32), scale: f32, draw: impl FnOnce(&Canvas)) -> Option<Image> {
    let pixels = ((size.0 * scale) as i32, (size.1 * scale) as i32);
    let mut surface = surfaces::raster_n32_premul(pixels)?;
    surface.canvas().scale((scale, scale));
    draw(surface.canvas());
    Some(surface.image_snapshot())
}

/// The picture and its smaller copies, each half as large as the one before. SkSL cannot choose a level of a texture, so
/// a shader that needs one takes the copy.
pub fn levels(image: Image, count: usize) -> Vec<Image> {
    let smaller = |image: &Image| {
        let size = ((image.width() / 2).max(1), (image.height() / 2).max(1));
        let mut surface = surfaces::raster_n32_premul(size)?;
        let paint = Paint::default();
        surface.canvas().draw_image_rect_with_sampling_options(
            image,
            None::<(&Rect, SrcRectConstraint)>,
            Rect::from_iwh(size.0, size.1),
            SamplingOptions::from(FilterMode::Linear),
            &paint,
        );
        Some(surface.image_snapshot())
    };
    std::iter::successors(Some(image), smaller)
        .take(count)
        .collect()
}

/// A picture as a child of a program that reads it from (0, 0) to (1, 1), clear outside.
pub fn unit_sampler(image: &Image) -> Option<Shader> {
    let unit = Matrix::scale((1.0 / image.width() as f32, 1.0 / image.height() as f32));
    raw_sampler(image, FilterMode::Linear, TileMode::Decal, Some(&unit))
}

/// SwiftUI's `Spring(duration:bounce:)`, for a bounce of 0 or more.
#[derive(Clone, Copy)]
pub struct Spring {
    pub duration: f64,
    pub bounce: f64,
}

/// A number on a spring. The solution is exact, so it does not depend on the frame rate.
#[derive(Clone, Copy, Default)]
pub struct Sprung {
    pub value: f64,
    pub velocity: f64,
}

impl Sprung {
    pub fn at(value: f64) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    pub fn move_to(&mut self, target: f64, spring: Spring, delta: f64) {
        let speed = std::f64::consts::TAU / spring.duration;
        let damping = (1.0 - spring.bounce) * speed;
        let turn = (speed * speed - damping * damping).max(0.0).sqrt();
        let (offset, push) = (
            self.value - target,
            self.velocity + damping * (self.value - target),
        );
        let fade = (-damping * delta).exp();
        // Without bounce the wave is a straight line.
        let (cosine, sine) = if turn > 1e-9 {
            ((turn * delta).cos(), (turn * delta).sin() / turn)
        } else {
            (1.0, delta)
        };
        let now = fade * (offset * cosine + push * sine);
        self.velocity = fade * (push * cosine - offset * turn * turn * sine) - damping * now;
        self.value = target + now;
    }
}

#[cfg(test)]
pub fn write_png(image: &Image, path: &str) {
    let data = image
        .encode(None, skia_safe::EncodedImageFormat::PNG, None)
        .unwrap();
    std::fs::write(path, data.as_bytes()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_is_the_same_at_any_frame_rate() {
        for bounce in [0.0, 0.3] {
            let spring = Spring {
                duration: 0.5,
                bounce,
            };
            let (mut once, mut often) = (Sprung::at(0.0), Sprung::at(0.0));
            once.move_to(1.0, spring, 0.2);
            for _ in 0..20 {
                often.move_to(1.0, spring, 0.01);
            }
            assert!((once.value - often.value).abs() < 1e-9);
            assert!((once.velocity - often.velocity).abs() < 1e-9);
            once.move_to(1.0, spring, 5.0);
            assert!((once.value - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn corners_are_those_of_swiftui() {
        // `UnevenRoundedRectangle` 128 by 74 with radii of 62 and 20, whose left side is too short for both.
        let path = rounded(Rect::from_wh(128.0, 74.0), [62.0, 62.0, 20.0, 20.0]);
        let has = |x: f32, y: f32| {
            path.points()
                .iter()
                .any(|point| (point.x - x).abs() < 0.01 && (point.y - y).abs() < 0.01)
        };
        assert!(has(34.1007, 4.04522) && has(54.2705, 0.0) && has(12.6299, 72.5018));
        let path = rounded(Rect::from_wh(144.0, 86.0), [28.0; 4]);
        assert!(
            path.points()
                .iter()
                .any(|point| (point.y - 55.5223).abs() < 0.01)
        );
    }
}

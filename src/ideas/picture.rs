//! What the card and the stickers share: drawing with SwiftUI's shapes, fonts and gradients, pictures made of it, and
//! numbers on SwiftUI's springs.

use bk::animation::Spring;
use bk::canvas::SystemFont;
use bk::shader::sampler;
use skia_safe::canvas::SrcRectConstraint;
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{
    Canvas, Color4f, FilterMode, Image, Matrix, Paint, Path, PathBuilder, Point, Rect,
    SamplingOptions, Shader, TileMode, paint, surfaces,
};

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

/// Writes one line of text on `baseline`, with `anchor` of its width to the left of `x`.
pub fn write(
    canvas: &Canvas,
    text: &str,
    font: &SystemFont,
    (x, baseline): (f32, f32),
    anchor: f32,
    paint: &Paint,
) {
    let line = font.resolve(text, f32::INFINITY);
    let corner = (x - line.width * anchor, baseline - line.baseline);
    line.draw(canvas, corner, paint);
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
    sampler(image, FilterMode::Linear, TileMode::Decal, Some(&unit))
}

/// A number on a spring.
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
        spring.update(&mut self.value, &mut self.velocity, target, delta);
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

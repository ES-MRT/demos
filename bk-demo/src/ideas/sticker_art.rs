//! The artwork of the stickers, in a square of 170 points with room for the white edge and the curl.

use skia_safe::{
    BlendMode, Canvas, ClipOp, Color4f, Paint, PathBuilder, Point, Rect, color_filters,
    image_filters, paint,
};

use bk::canvas::{FontDesign, SystemFont};

use super::picture::{
    capsule, centered, circle, dashed, line, linear, opacity, picture, radial, rgb, rounded, solid,
    write,
};

pub const NAMES: [&str; 7] = [
    "Planet",
    "Cassette",
    "Summit Patch",
    "Fried Egg",
    "Mushroom",
    "Speech Bubble",
    "Daisy",
];
pub const SIDE: f64 = 170.0;
const MIDDLE: f32 = 85.0;
const INK: Color4f = rgb(0.13, 0.10, 0.25);
const WHITE: Color4f = rgb(1.0, 1.0, 1.0);

/// The picture on top of its own silhouette, thickened in white.
pub fn sticker(canvas: &Canvas, art: usize) {
    let draw = [planet, cassette, patch, egg, mushroom, bubble, daisy][art];
    let side = SIDE as f32;
    let Some(image) = picture((side, side), 3.0, draw) else {
        return;
    };
    let mut white = Paint::default();
    white.set_color_filter(color_filters::blend(
        skia_safe::Color::WHITE,
        BlendMode::SrcIn,
    ));
    canvas.save();
    canvas.scale((1.0 / 3.0, 1.0 / 3.0));
    let sampling = skia_safe::SamplingOptions::from(skia_safe::FilterMode::Linear);
    for step in 0..32 {
        let angle = step as f32 / 32.0 * std::f32::consts::TAU;
        let place = Point::new(angle.cos(), angle.sin()) * 18.0;
        canvas.draw_image_with_sampling_options(&image, place, sampling, Some(&white));
    }
    canvas.draw_image(&image, (0.0, 0.0), None);
    canvas.restore();
}

fn turned(canvas: &Canvas, degrees: f32, middle: (f32, f32), draw: impl FnOnce()) {
    canvas.save();
    canvas.rotate(degrees, Some(middle.into()));
    draw();
    canvas.restore();
}

fn rounded_text(size: f32, weight: i32) -> SystemFont {
    SystemFont::new(size)
        .weight(weight)
        .design(FontDesign::Rounded)
}

fn write_centered(canvas: &Canvas, text: &str, font: SystemFont, baseline: f32, color: Color4f) {
    write(canvas, text, &font, (MIDDLE, baseline), 0.5, &solid(color));
}

/// From the top of a shape to its bottom.
fn falling(rect: Rect, colors: &[Color4f]) -> Paint {
    linear(colors, (rect.left, rect.top), (rect.left, rect.bottom))
}

/// An arc like a smile, with its ends `rise` degrees below the horizon.
fn smile(canvas: &Canvas, y: f32, radius: f32, rise: f32, width: f32) {
    let mut pen = line(solid(INK), width);
    pen.set_stroke_cap(paint::Cap::Round);
    let oval = centered(MIDDLE, y, radius * 2.0, radius * 2.0);
    canvas.draw_arc(oval, rise, 180.0 - rise * 2.0, false, &pen);
}

fn planet(canvas: &Canvas) {
    turned(canvas, -20.0, (MIDDLE, MIDDLE), || {
        let oval = centered(MIDDLE, MIDDLE, 128.0, 36.0);
        let sunrise = [rgb(1.0, 0.84, 0.40), rgb(1.0, 0.52, 0.50)];
        let ring = line(linear(&sunrise, (oval.left, 0.0), (oval.right, 0.0)), 9.0);
        canvas.draw_oval(oval, &ring);
        canvas.save();
        let globe = PathBuilder::new()
            .add_circle((MIDDLE, MIDDLE), 44.0, None)
            .detach();
        canvas.clip_path(&globe, ClipOp::Intersect, true);
        let violet = [rgb(0.56, 0.42, 1.0), rgb(0.24, 0.16, 0.66)];
        canvas.draw_paint(&linear(&violet, (41.0, 41.0), (129.0, 129.0)));
        let bands = [
            (57.0, 7.0, -18.0, rgb(0.76, 0.66, 1.0)),
            (73.0, 10.0, 22.0, rgb(0.40, 0.88, 0.88)),
            (92.0, 5.0, -26.0, opacity(rgb(0.76, 0.66, 1.0), 0.6)),
        ];
        for (top, height, shift, color) in bands {
            let band = Rect::from_xywh(41.0 + shift, top, 88.0, height);
            canvas.draw_path(&capsule(band), &solid(color));
        }
        canvas.restore();
        canvas.save();
        canvas.clip_rect(Rect::from_xywh(10.0, 85.0, 150.0, 40.0), None, Some(true));
        canvas.draw_oval(oval, &ring);
        canvas.restore();
    });
}

fn cassette(canvas: &Canvas) {
    let plate = |rect: Rect, radius: f32, color: Color4f| {
        canvas.draw_path(&rounded(rect, [radius; 4]), &solid(color));
    };
    plate(
        centered(MIDDLE, MIDDLE, 138.0, 90.0),
        11.0,
        rgb(1.0, 0.42, 0.36),
    );
    plate(
        centered(MIDDLE, 76.0, 120.0, 55.0),
        6.0,
        rgb(1.0, 0.95, 0.84),
    );
    let stripes = [
        rgb(1.0, 0.76, 0.28),
        rgb(0.16, 0.70, 0.68),
        rgb(0.16, 0.36, 0.62),
    ];
    for (index, color) in stripes.into_iter().enumerate() {
        let height = 19.0 / 3.0;
        let top = 80.5 + index as f32 * height;
        canvas.draw_rect(Rect::from_xywh(25.0, top, 120.0, height), &solid(color));
    }
    write_centered(canvas, "night drive", rounded_text(13.0, 700), 65.0, INK);
    canvas.draw_path(&capsule(centered(MIDDLE, 88.0, 74.0, 26.0)), &solid(INK));
    for x in [MIDDLE - 20.5, MIDDLE + 20.5] {
        circle(
            canvas,
            x,
            88.0,
            6.5,
            &dashed(line(solid(WHITE), 5.0), 3.6, 3.25),
        );
    }
    let foot = rounded(centered(MIDDLE, 121.5, 82.0, 17.0), [7.0, 7.0, 0.0, 0.0]);
    canvas.draw_path(&foot, &solid(rgb(0.80, 0.26, 0.27)));
}

fn patch(canvas: &Canvas) {
    let night = rgb(0.07, 0.20, 0.28);
    let polygon = |points: &[(f32, f32)], color: Color4f| {
        let points: Vec<Point> = points
            .iter()
            .map(|&(x, y)| Point::new(x + 20.0, y + 20.0))
            .collect();
        let path = PathBuilder::new().add_polygon(&points, true).detach();
        canvas.draw_path(&path, &solid(color));
    };
    canvas.save();
    let round = PathBuilder::new()
        .add_circle((MIDDLE, MIDDLE), 65.0, None)
        .detach();
    canvas.clip_path(&round, ClipOp::Intersect, true);
    let dusk = [
        rgb(0.10, 0.28, 0.46),
        rgb(0.95, 0.52, 0.42),
        rgb(1.0, 0.84, 0.52),
    ];
    canvas.draw_paint(&linear(&dusk, (0.0, 20.0), (0.0, 150.0)));
    circle(
        canvas,
        MIDDLE + 14.0,
        MIDDLE - 14.0,
        20.0,
        &solid(rgb(1.0, 0.95, 0.78)),
    );
    polygon(
        &[
            (0.0, 104.0),
            (42.0, 50.0),
            (62.0, 74.0),
            (80.0, 58.0),
            (130.0, 112.0),
            (130.0, 134.0),
            (0.0, 134.0),
        ],
        rgb(0.15, 0.36, 0.44),
    );
    polygon(
        &[
            (42.0, 50.0),
            (28.0, 68.0),
            (37.0, 65.0),
            (43.0, 73.0),
            (49.0, 65.0),
            (55.0, 66.0),
        ],
        WHITE,
    );
    let hill = PathBuilder::new()
        .move_to((20.0, 120.0))
        .quad_to((82.0, 94.0), (150.0, 114.0))
        .line_to((150.0, 154.0))
        .line_to((20.0, 154.0))
        .detach();
    canvas.draw_path(&hill, &solid(night));
    let motto = rounded_text(13.0, 800).tracking(1.5);
    write_centered(canvas, "GO SLOWLY", motto, 130.0, rgb(1.0, 0.90, 0.70));
    canvas.restore();
    circle(canvas, MIDDLE, MIDDLE, 65.0, &line(solid(night), 5.0));
    let stitches = dashed(line(solid(rgb(1.0, 0.84, 0.52)), 1.4), 4.0, 3.0);
    circle(canvas, MIDDLE, MIDDLE, 59.0, &stitches);
}

fn egg(canvas: &Canvas) {
    let white = PathBuilder::new()
        .move_to((30.0, 88.0))
        .cubic_to((14.0, 50.0), (46.0, 40.0), (72.0, 26.0))
        .cubic_to((102.0, 10.0), (134.0, 24.0), (142.0, 58.0))
        .cubic_to((152.0, 90.0), (142.0, 104.0), (122.0, 122.0))
        .cubic_to((92.0, 154.0), (42.0, 140.0), (30.0, 88.0))
        .detach();
    let shell = [rgb(0.99, 0.97, 0.93), rgb(0.90, 0.87, 0.86)];
    canvas.draw_path(&white, &linear(&shell, (0.0, 0.0), (0.0, 170.0)));
    let mut yolk = radial(
        [rgb(1.0, 0.82, 0.25), rgb(1.0, 0.60, 0.10)],
        (56.0, 56.0),
        6.0,
        58.0,
    );
    // The radius of a SwiftUI shadow is the sigma of its blur.
    let shade = opacity(rgb(0.75, 0.55, 0.35), 0.45);
    yolk.set_image_filter(image_filters::drop_shadow(
        (0.0, 3.0),
        (3.0, 3.0),
        shade,
        None,
        None,
        None,
    ));
    circle(canvas, MIDDLE, MIDDLE, 29.0, &yolk);
    turned(canvas, -35.0, (72.0, 70.0), || {
        canvas.draw_path(
            &capsule(centered(72.0, 70.0, 17.0, 7.0)),
            &solid(opacity(WHITE, 0.9)),
        );
    });
    for x in [MIDDLE - 9.5, MIDDLE + 9.5] {
        circle(canvas, x, 86.0, 2.5, &solid(INK));
    }
    smile(canvas, 88.0, 5.0, 10.0, 2.2);
}

fn mushroom(canvas: &Canvas) {
    let stem = centered(MIDDLE, 112.0, 48.0, 66.0);
    let cream = [rgb(0.90, 0.78, 0.66), rgb(1.0, 0.95, 0.87)];
    canvas.draw_path(
        &rounded(stem, [12.0, 12.0, 24.0, 24.0]),
        &falling(stem, &cream),
    );
    let cap = centered(MIDDLE, 63.0, 128.0, 74.0);
    let red = [rgb(1.0, 0.40, 0.42), rgb(0.78, 0.12, 0.30)];
    canvas.draw_path(&rounded(cap, [62.0, 62.0, 20.0, 20.0]), &falling(cap, &red));
    for (width, x, y) in [
        (25.0, -10.0, -9.0),
        (17.0, 31.0, 3.0),
        (14.0, -43.0, 13.0),
        (9.0, 14.0, -27.0),
    ] {
        circle(
            canvas,
            MIDDLE + x,
            63.0 + y,
            width / 2.0,
            &solid(rgb(1.0, 0.95, 0.90)),
        );
    }
}

fn bubble(canvas: &Canvas) {
    let tail = PathBuilder::new()
        .move_to((48.0, 104.0))
        .line_to((40.0, 142.0))
        .line_to((84.0, 108.0))
        .detach();
    canvas.draw_path(&tail, &solid(rgb(0.10, 0.72, 0.62)));
    let body = centered(MIDDLE, 70.0, 144.0, 86.0);
    let mint = [rgb(0.30, 0.88, 0.70), rgb(0.08, 0.68, 0.62)];
    canvas.draw_path(&rounded(body, [28.0; 4]), &falling(body, &mint));
    turned(canvas, -4.0, (MIDDLE, 69.0), || {
        write_centered(canvas, "it works on", rounded_text(15.0, 700), 54.0, INK);
        write_centered(canvas, "mine", rounded_text(39.0, 900), 91.0, INK);
    });
}

fn daisy(canvas: &Canvas) {
    let petal = centered(MIDDLE, MIDDLE - 38.0, 33.0, 58.0);
    let pink = [rgb(1.0, 0.86, 0.92), rgb(1.0, 0.60, 0.80)];
    for index in 0..9 {
        turned(canvas, index as f32 * 40.0, (MIDDLE, MIDDLE), || {
            canvas.draw_path(&capsule(petal), &falling(petal, &pink));
        });
    }
    circle(canvas, MIDDLE, MIDDLE, 23.0, &solid(rgb(1.0, 0.78, 0.22)));
    for x in [MIDDLE - 8.25, MIDDLE + 8.25] {
        canvas.draw_path(&capsule(centered(x, 82.0, 4.5, 8.0)), &solid(INK));
    }
    smile(canvas, 89.0, 7.0, 15.0, 2.4);
}

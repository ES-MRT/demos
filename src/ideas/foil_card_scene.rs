use std::f32::consts::{PI, TAU};

use bk::animation::Spring;
use bk::canvas::{CanvasContext, Drawing, FontDesign, SystemFont};
use bk::shader::ShaderFunction;
use skia_safe::{
    BlendMode, Canvas, Color4f, FilterMode, Image, Matrix, MipmapMode, Paint, Path, PathBuilder,
    Point, Rect, SamplingOptions, Shader, TileMode,
};

use super::picture::{
    Sprung, capsule, centered, circle, dashed, levels, line, linear, opacity, picture, radial, rgb,
    rounded, solid, unit_sampler, write,
};

/// The names in the order of the numbers the shader gets.
pub const FINISHES: [&str; 5] = ["Rainbow", "Etched", "Glitter", "Sunburst", "Ice"];

pub struct FoilCardScene {
    /// Where the pointer is, from -1 to 1. `None` lets the card sway by itself.
    pointer: Option<(f64, f64)>,
    key_tilt: Option<(f64, f64)>,
    pub is_flipped: bool,
    pub is_dark: bool,
    pub reduce_motion: bool,
    finish: usize,
    old_finish: usize,
    finish_mix: f32,
    time: f64,
    pitch: Sprung,
    yaw: Sprung,
    flip: Sprung,
    size: (f64, f64),
    program: Option<ShaderFunction>,
    /// The printed layers from the deepest to the nearest, the back, and a small copy of the bird for its shadow.
    art: Vec<Shader>,
}

impl FoilCardScene {
    pub fn new() -> Self {
        let program = ShaderFunction::new(SHADER)
            .inspect_err(|error| eprintln!("the foil does not compile: {error}"))
            .ok();
        Self {
            pointer: None,
            key_tilt: None,
            is_flipped: false,
            is_dark: false,
            reduce_motion: false,
            finish: 0,
            old_finish: 0,
            finish_mix: 1.0,
            time: 0.0,
            pitch: Sprung::at(0.12),
            yaw: Sprung::at(-0.3),
            flip: Sprung::default(),
            size: (1.0, 1.0),
            program,
            art: art().unwrap_or_default(),
        }
    }

    fn point(&mut self, pointer: Option<(f64, f64)>) {
        self.pointer = pointer;
        if pointer.is_some() {
            self.key_tilt = None;
        }
    }

    /// The pointer is at `place`, in points, or has left.
    pub fn point_at(&mut self, place: Option<bk::gesture::Point>) {
        let unit =
            |at: f32, size: f64| (f64::from(at) / size.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
        self.point(place.map(|(x, y)| (unit(x, self.size.0), unit(y, self.size.1))));
    }

    /// Changes the finish, from the one that shows.
    pub fn show(&mut self, finish: usize) {
        if finish != self.finish {
            self.old_finish = std::mem::replace(&mut self.finish, finish);
            self.finish_mix = 0.0;
        }
    }

    /// Tilts a step further to the right or down, for the arrow keys.
    pub fn nudge(&mut self, right: f64, down: f64) {
        let tilt = self.key_tilt.or(self.pointer).unwrap_or_default();
        self.key_tilt = Some((
            (tilt.0 + right * 0.25).clamp(-1.0, 1.0),
            (tilt.1 + down * 0.25).clamp(-1.0, 1.0),
        ));
    }

    fn advance(&mut self, delta: f32) {
        let step = f64::from(delta);
        if !self.reduce_motion {
            self.time += step;
        }
        self.finish_mix = (self.finish_mix + delta * 2.5).min(1.0);
        // Two slow waves that never line up keep the sway from looking like a loop.
        let sway = if self.reduce_motion {
            (-0.5, -0.3)
        } else {
            (
                0.75 * (self.time * 0.55 - 0.9).sin(),
                0.5 * (self.time * 0.83 - 0.6).sin(),
            )
        };
        let led = self.key_tilt.or(self.pointer);
        let target = led.unwrap_or(sway);
        let spring = Spring::new;
        let lean = match led {
            Some(_) => spring(0.45, 0.3),
            None => spring(1.6, 0.0),
        };
        self.pitch.move_to(target.1 * 0.36, lean, step);
        self.yaw.move_to(target.0 * 0.5, lean, step);
        let side = if self.is_flipped {
            std::f64::consts::PI
        } else {
            0.0
        };
        if self.reduce_motion {
            self.flip = Sprung::at(side);
        }
        self.flip.move_to(side, spring(0.8, 0.28), step);
    }
}

impl Drawing for FoilCardScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.size = (context.width.into(), context.height.into());
        self.advance(delta);
        let Some(program) = &self.program else { return };
        let (pitch, yaw) = (self.pitch.value as f32, self.yaw.value as f32);
        let mix = self.finish_mix * self.finish_mix * (3.0 - 2.0 * self.finish_mix);
        let shader = program.shader(
            &[
                ("size", &[context.width, context.height]),
                ("scale", &[context.scale]),
                ("tilt", &[pitch, yaw + self.flip.value as f32]),
                ("light", &[yaw, -pitch]),
                ("finishes", &[self.old_finish as f32, self.finish as f32]),
                ("mixing", &[mix]),
                ("dark", &[if self.is_dark { 1.0 } else { 0.0 }]),
                // The card stays above the controls, which take a second line in a narrow window.
                (
                    "controls",
                    &[if context.width < 560.0 { 104.0 } else { 68.0 }],
                ),
            ],
            &self.art,
        );
        let mut paint = Paint::default();
        paint.set_shader(shader);
        if paint.shader().is_some() {
            let area = Rect::from_wh(context.width, context.height);
            context.canvas.draw_rect(area, &paint);
        }
    }
}

const SHADER: &str = r#"
uniform float2 size, tilt, light, finishes;
uniform float scale, mixing, dark, controls;
uniform shader sky, sun, sea, frame, bird, lettering, back, birdShade;

// Lengths are in card heights.
const float2 halfCard = float2(0.358, 0.5);
const float wallDepth = 0.42;

float hash(float2 p) { p = fract(p * float2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float2 hash2(float2 p) { float a = hash(p); return float2(a, hash(p + a + 7.1)); }
float2 direction(float a) { return float2(cos(a), sin(a)); }
float cardEdge(float2 p) {
    float2 q = abs(p) - halfCard + 0.036;
    return length(max(q, float2(0))) + min(max(q.x, q.y), 0.0) - 0.036;
}

float bell(float x, float middle, float width) { x = (x - middle) / width; return exp(-x * x); }
// The color of a wavelength in nanometers.
float3 spectrum(float w) {
    return float3(bell(w, 612.0, 52.0) + 0.38 * bell(w, 432.0, 26.0), bell(w, 540.0, 44.0), bell(w, 458.0, 36.0));
}
// Grooves `spacing` nm apart send wavelength spacing * u / n our way, for every whole n.
float3 diffract(float u) {
    const float spacing = 3000.0;
    float3 sum = float3(0);
    for (int i = 1; i <= 5; i++) {
        float n = float(i);
        sum += spectrum(abs(u) * spacing / n) / (0.75 + 0.25 * n);
    }
    return sum + 0.35 * exp(-u * u * 500.0);
}

// Nearest and second nearest point of a jittered grid: xy the cell, z the distance to its border.
float3 shards(float2 p) {
    float2 cell = floor(p), best = float2(0);
    float first = 9.0, second = 9.0;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            float2 id = cell + float2(float(x), float(y));
            float d = length(id + 0.1 + 0.8 * hash2(id) - p);
            if (d < first) { second = first; first = d; best = id; } else if (d < second) { second = d; }
        }
    }
    return float3(best, second - first);
}

float land(float2 p) {
    return sin(p.x * 7.0 + 1.7 * sin(p.y * 5.0)) + sin(p.y * 9.0 + 1.3 * sin(p.x * 6.0 + 1.0)) + 0.7 * sin((p.x - p.y) * 11.0);
}

// `h` is the direction to the light plus the direction to the eye, in the card's own space. SkSL has no `fwidth`:
// `right` and `down` say how far `p` moves from one pixel to the next.
float3 foil(int finish, float2 p, float2 h, float2 right, float2 down) {
    if (finish == 0) {  // Straight grooves, slightly wavy like rolled film.
        float bend = 0.35 + 0.16 * sin(p.y * 7.0 + sin(p.x * 9.0)) + 0.05 * sin(p.x * 34.0);
        return diffract(dot(direction(bend), h)) * 0.95;
    }
    if (finish == 1) {  // Grooves follow the contour lines of an invented landscape.
        float2 e = float2(0.004, 0);
        float z = land(p);
        float2 slope = float2(land(p + e.xy) - z, land(p + e.yx) - z) / e.x;
        float2 across = slope / (length(slope) + 0.001);
        float period = z * 26.0;
        float change = 26.0 * (abs(dot(slope, right)) + abs(dot(slope, down)));
        float soft = clamp(1.4 - change * 0.35, 0.0, 1.0);
        float line = mix(0.5, 0.5 + 0.5 * cos(period), soft);
        float ridge = max(0.0, dot(across, normalize(h + 0.001)) * sin(period));
        return diffract(dot(across, h) * 0.8 + 0.1) * (0.35 + 1.1 * line) + 0.35 * ridge * soft;
    }
    if (finish == 2) {  // Two sizes of flake, each glued on at its own angle.
        float3 sum = diffract(dot(direction(0.5), h)) * 0.28;
        for (int i = 0; i < 2; i++) {
            float3 flake = shards(p * (i == 0 ? 62.0 : 27.0) + float(i) * 9.0);
            float2 r = hash2(flake.xy + 3.0);
            float2 lean = (hash2(flake.xy + 11.0) - 0.5) * 2.1;
            float flash = exp(-dot(h - lean, h - lean) * 15.0);
            sum += (diffract(dot(direction(r.x * 6.28), h) + r.y * 0.3) * 0.9 + 0.8) * flash * (i == 0 ? 1.5 : 1.0)
                * smoothstep(0.0, 0.12, flake.z);
        }
        return sum;
    }
    if (finish == 3) {  // Rays from the middle of the sun, every other one cut the other way.
        float2 q = p - float2(0, 0.12);
        float around = atan(q.y, q.x) / 6.2832 * 44.0;
        float ray = floor(around);
        float a = (ray + 0.5) / 44.0 * 6.2832 + (mod(abs(ray), 2.0) < 1.0 ? 0.35 : -0.35);
        float side = abs(fract(around) - 0.5);
        float2 slope = float2(-q.y, q.x) / max(dot(q, q), 0.000001) / 6.2832 * 44.0;
        float change = abs(dot(slope, right)) + abs(dot(slope, down));
        float cut = 1.0 - smoothstep(0.5 - max(0.04, change * 1.5), 0.5, side);
        float rings = 0.85 + 0.15 * sin(length(q) * 190.0);
        return diffract(dot(direction(a), h) + 0.05 * length(q)) * mix(0.55, 1.0, cut) * rings * smoothstep(0.0, 0.05, length(q));
    }
    float3 shard = shards(p * 6.5);  // Broken ice: one groove direction for each shard.
    float2 r = hash2(shard.xy + 1.0);
    float2 lean = (r - 0.5) * 0.5;
    float flash = 0.75 + 1.0 * exp(-dot(h - lean, h - lean) * 7.0);
    return diffract(dot(direction(r.x * 6.28), h) * 0.8 + 0.12 * r.y) * flash + 0.5 * (1.0 - smoothstep(0.0, 0.05, shard.z)) * flash;
}

float2 toPicture(float2 p) { return float2(p.x, -p.y) / (halfCard * 2.0) + 0.5; }

void lay(inout float3 print, inout float shine, float4 layer, float shines) {
    print = print * (1.0 - layer.a) + layer.rgb;
    shine = mix(shine, shines, layer.a);
}

half4 main(float2 place) {
    float unit = min((size.y - controls) * 0.88, size.x * 0.86 / 0.716);
    float2 screen = (place - size * 0.5 + float2(0, controls / 2.0)) / unit * float2(1, -1);
    float pixel = 1.0 / (unit * scale);

    float cx = cos(tilt.x), sx = sin(tilt.x), cy = cos(tilt.y), sy = sin(tilt.y);
    // Columns: the card's right, up and outward directions in the room. A vector before it goes from the room to the card.
    float3x3 turn = float3x3(float3(cy, 0, -sy), float3(sx * sy, cx, sx * cy), float3(cx * sy, -sx, cx * cy));
    float3 eye = float3(0, 0, 2.7);
    float3 ray = normalize(float3(screen, 0) - eye);
    float3 lamp = float3(-0.55 + 0.5 * light.x, 0.95 + 0.4 * light.y, 1.7);

    // The wall behind, lit from the top left.
    float2 wall = (eye + ray * (eye.z + wallDepth) / -ray.z).xy;
    float fall = length(wall - float2(-0.35, 0.45));
    float3 color = mix(mix(float3(0.965, 0.945, 0.975), float3(0.765, 0.735, 0.865), smoothstep(0.0, 1.9, fall)),
                       mix(float3(0.175, 0.150, 0.300), float3(0.030, 0.026, 0.062), smoothstep(0.0, 1.5, fall)), dark);
    // The foil throws a faint rainbow on the wall, opposite to where the card leans.
    float2 thrown = wall - float2(1.1 * sin(tilt.y), 0.1 - 0.9 * light.y);
    float3 spill = diffract(0.12 + 0.12 * length(thrown * float2(1, 0.8))) * exp(-dot(thrown, thrown) * 2.2);
    color += spill * mix(0.05, 0.10, dark);
    // Shadow: does the card stand between this spot and the lamp?
    float3 spot = float3(wall, -wallDepth) * turn, lampIn = lamp * turn;
    float3 toLamp = lampIn - spot;
    float along = abs(toLamp.z) < 0.001 ? -1.0 : -spot.z / toLamp.z;
    float2 crossing = (spot + toLamp * along).xy;
    float shade = (1.0 - smoothstep(-0.20, 0.16, cardEdge(crossing))) * step(0.0, along);
    color *= 1.0 - shade * mix(0.42, 0.72, dark);
    color += (hash(floor(place * scale) + 0.5) - 0.5) / 255.0;

    // The card, in its own space. It is a stack of thin sheets, so its cut edge shows.
    float3 from = eye * turn, way = ray * turn;
    float face = sign(from.z);
    float2 hit = float2(0);
    float cover = 0.0, edge = 0.0;
    for (int i = 0; i < 5; i++) {
        float z = face * (0.006 - 0.003 * float(i));
        float3 at = from + way * ((z - from.z) / way.z);
        float c = 1.0 - smoothstep(-pixel, pixel, cardEdge(at.xy));
        if (i == 0) { hit = at.xy; cover = c; }
        edge = max(edge, c);
    }
    if (edge <= 0.0) return half4(half3(color), 1);

    float2 slide = way.xy / max(abs(way.z), 0.2);
    float3 toLight = normalize(lampIn - float3(hit, 0));
    float3 h = toLight - way;
    h.x *= face;
    float2 p = float2(hit.x * face, hit.y);
    slide.x *= face;
    float3 print;
    float shine;
    if (face > 0.0) {
        print = sky.eval(toPicture(p + slide * 0.17)).rgb;
        shine = 0.85;
        lay(print, shine, sun.eval(toPicture(p + slide * 0.11)), 0.55);
        lay(print, shine, sea.eval(toPicture(p + slide * 0.045)), 0.6);
        lay(print, shine, frame.eval(toPicture(p)), 0.95);
        // The bird casts a shadow on everything behind it.
        print *= 1.0 - 0.45 * birdShade.eval(toPicture(p + float2(-0.012, 0.022) + slide * 0.02)).a;
        lay(print, shine, bird.eval(toPicture(p - slide * 0.045)), 0.42);
        lay(print, shine, lettering.eval(toPicture(p)), 0.06);
    } else {
        print = back.eval(toPicture(p)).rgb;
        shine = smoothstep(0.12, 0.6, dot(print, float3(0.3, 0.59, 0.11))) * 0.9 + 0.12;
    }

    // Where the rays of the next pixels meet the card.
    float3 nextRight = (float3(screen + float2(pixel, 0), 0) - eye) * turn;
    float3 nextDown = (float3(screen - float2(0, pixel), 0) - eye) * turn;
    float2 front = float2(face, 1);
    float2 right = (from - nextRight * (from.z / nextRight.z)).xy, down = (from - nextDown * (from.z / nextDown.z)).xy;
    float2 middle = (from - way * (from.z / way.z)).xy;
    right = (right - middle) * front;
    down = (down - middle) * front;
    float3 gleam = foil(int(finishes.y), p, h.xy, right, down);
    if (mixing < 1.0) gleam = mix(foil(int(finishes.x), p, h.xy, right, down), gleam, mixing);
    // Like a dodge blend: bright ink takes much more of the foil than dark ink.
    print = print * (1.0 - 0.22 * shine) + gleam * shine * (0.13 + 0.62 * print);
    float facing = saturate(dot(normalize(h), float3(0, 0, face)));
    print += 0.30 * pow(facing, 220.0) + 0.13 * pow(facing, 28.0);
    print *= 0.86 + 0.2 * saturate(dot(toLight, float3(0, 0, face)));
    print += 0.22 * (1.0 - smoothstep(0.0, 0.006, abs(cardEdge(hit) + 0.004)));

    float3 paper = mix(float3(0.93, 0.90, 0.86), float3(0.60, 0.57, 0.62), smoothstep(-0.3, 0.3, hit.x * face + hit.y));
    float3 card = mix(paper, saturate(print), cover);
    return half4(half3(mix(color, card, edge)), 1);
}
"#;

const WIDTH: f32 = 358.0;
const HEIGHT: f32 = 500.0;
const INK: Color4f = rgb(0.05, 0.07, 0.20);
const CREAM: Color4f = rgb(1.0, 0.94, 0.82);
const GOLD: Color4f = rgb(0.96, 0.77, 0.42);
const SUN: Point = Point::new(179.0, 190.0);

/// The children of the shader, in its order.
fn art() -> Option<Vec<Shader>> {
    let unit = Matrix::scale((1.0 / (WIDTH * 3.0), 1.0 / (HEIGHT * 3.0)));
    let printed = |draw: fn(&Canvas), tile: TileMode| {
        let image = picture((WIDTH, HEIGHT), 3.0, draw)?;
        let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear);
        image
            .with_default_mipmaps()?
            .to_raw_shader((tile, tile), sampling, Some(&unit))
    };
    let small = |image: Image| unit_sampler(levels(image, 5).last()?);
    Some(vec![
        printed(sky, TileMode::Clamp)?,
        printed(sun, TileMode::Decal)?,
        printed(sea, TileMode::Decal)?,
        printed(border, TileMode::Decal)?,
        printed(bird, TileMode::Decal)?,
        printed(lettering, TileMode::Decal)?,
        printed(back, TileMode::Clamp)?,
        small(picture((WIDTH, HEIGHT), 3.0, bird)?)?,
    ])
}

fn sky(canvas: &Canvas) {
    let dusk = [
        rgb(0.07, 0.05, 0.25),
        rgb(0.30, 0.12, 0.48),
        rgb(0.80, 0.26, 0.50),
        rgb(1.0, 0.58, 0.42),
    ];
    canvas.draw_paint(&linear(&dusk, (0.0, 0.0), (0.0, 360.0)));
    // The golden angle spreads the stars without clumps.
    for index in 0..90 {
        let (angle, radius) = (index as f32 * 2.39996, 24.0 * (index as f32).sqrt() + 60.0);
        let (dot, alpha) = if index % 7 == 0 {
            (1.7, 0.95)
        } else {
            (0.8, 0.6)
        };
        let star = SUN + Point::new(angle.cos(), angle.sin()) * radius;
        circle(canvas, star.x, star.y, dot, &solid(opacity(CREAM, alpha)));
    }
}

fn sun(canvas: &Canvas) {
    let ring = |radius: f32, paint: Paint| circle(canvas, SUN.x, SUN.y, radius, &paint);
    let ink = |color: Color4f, alpha: f32, width: f32| line(solid(opacity(color, alpha)), width);
    ring(116.0, ink(GOLD, 0.9, 1.0));
    ring(126.0, dashed(ink(CREAM, 0.75, 6.0), 1.5, 9.5));
    ring(138.0, ink(GOLD, 0.7, 0.7));
    ring(168.0, dashed(ink(CREAM, 0.6, 0.6), 2.0, 5.0));
    let glow = [
        rgb(1.0, 0.93, 0.66),
        rgb(1.0, 0.62, 0.36),
        rgb(0.93, 0.27, 0.42),
    ];
    ring(102.0, linear(&glow, (179.0, 88.0), (179.0, 292.0)));
    // Slits that widen toward the horizon.
    let mut cut = solid(rgb(0.0, 0.0, 0.0));
    cut.set_blend_mode(BlendMode::DstOut);
    for index in 0..6 {
        let index = index as f32;
        canvas.draw_rect(
            Rect::from_xywh(70.0, 222.0 + index * 13.0, 220.0, 1.5 + index),
            &cut,
        );
    }
}

fn sea(canvas: &Canvas) {
    let tones = [
        rgb(0.99, 0.78, 0.60),
        rgb(0.32, 0.75, 0.78),
        rgb(0.12, 0.48, 0.66),
        rgb(0.07, 0.24, 0.47),
    ];
    scales(canvas, 0..14, 318.0, tones, 34.0);
}

/// Rows of overlapping scales with rings, each row half a scale to the side.
fn scales(canvas: &Canvas, rows: std::ops::Range<i32>, top: f32, tones: [Color4f; 4], radius: f32) {
    for row in rows {
        let shift = if row % 2 == 0 { 0.0 } else { radius };
        for column in -1..=(WIDTH / radius / 2.0) as i32 + 1 {
            let x = column as f32 * radius * 2.0 + shift + 9.0;
            let y = top + row as f32 * radius * 0.5 + radius * 0.3;
            for (index, tone) in tones.into_iter().enumerate() {
                circle(
                    canvas,
                    x,
                    y,
                    radius * (1.0 - index as f32 * 0.23),
                    &solid(tone),
                );
            }
        }
    }
}

fn border(canvas: &Canvas) {
    let brass = [
        rgb(0.98, 0.86, 0.62),
        rgb(0.80, 0.55, 0.36),
        rgb(0.97, 0.80, 0.56),
    ];
    canvas.draw_paint(&linear(&brass, (0.0, 0.0), (WIDTH, HEIGHT)));
    let window = rounded(
        Rect::from_ltrb(16.0, 16.0, WIDTH - 16.0, HEIGHT - 16.0),
        [104.0, 104.0, 0.0, 0.0],
    );
    let mut cut = solid(rgb(0.0, 0.0, 0.0));
    cut.set_blend_mode(BlendMode::DstOut);
    canvas.draw_path(&window, &cut);
    canvas.draw_path(&window, &line(solid(opacity(INK, 0.85)), 1.6));
    let panel = centered(179.0, 432.0, 326.0, 104.0);
    canvas.draw_path(&rounded(panel, [26.0, 26.0, 12.0, 12.0]), &solid(INK));
    let inner = rounded(panel.with_inset((4.0, 4.0)), [22.0, 22.0, 8.0, 8.0]);
    canvas.draw_path(&inner, &line(solid(opacity(GOLD, 0.7)), 0.8));
}

/// One feather from its root, `turn` radians clockwise from straight up.
fn feather(root: (f32, f32), turn: f32, length: f32, width: f32) -> Path {
    let mut place = Matrix::translate(root);
    place.pre_rotate(turn.to_degrees(), None);
    PathBuilder::new()
        .move_to((0.0, 0.0))
        .cubic_to(
            (-width, -length * 0.35),
            (-width * 0.75, -length * 0.9),
            (0.0, -length),
        )
        .cubic_to(
            (width * 0.75, -length * 0.9),
            (width, -length * 0.35),
            (0.0, 0.0),
        )
        .detach_and_transform(&place)
}

fn bird(canvas: &Canvas) {
    let (teal, sky) = (rgb(0.05, 0.55, 0.62), rgb(0.45, 0.90, 0.88));
    let (night, coral) = (rgb(0.08, 0.13, 0.40), rgb(1.0, 0.45, 0.36));
    let draw =
        |root: (f32, f32), turn: f32, length: f32, width: f32, near: Color4f, far: Color4f| {
            let path = feather(root, turn, length, width);
            canvas.draw_path(&path, &radial([near, far], root, 0.0, length));
            canvas.draw_path(&path, &line(solid(opacity(CREAM, 0.85)), 0.9));
        };
    let every_other =
        |index: i32, even: Color4f, odd: Color4f| if index % 2 == 0 { even } else { odd };
    for index in -2i32..=2 {
        let length = 118.0 - 14.0 * index.abs() as f32;
        let far = every_other(index, coral, GOLD);
        draw(
            (179.0, 262.0),
            PI + index as f32 * 0.2,
            length,
            13.0,
            teal,
            far,
        );
    }
    for side in [-1.0, 1.0] {
        let root = (179.0 + side * 11.0, 228.0);
        for index in 0..9 {
            let part = index as f32 / 8.0;
            let far = every_other(index, teal, sky);
            draw(
                root,
                side * (0.32 + 1.62 * part),
                172.0 - 66.0 * part,
                17.0,
                night,
                far,
            );
        }
        for index in 0..7 {
            let part = index as f32 / 6.0;
            draw(
                root,
                side * (0.42 + 1.45 * part),
                96.0 - 34.0 * part,
                13.0,
                coral,
                GOLD,
            );
        }
    }
    for index in -1..=1 {
        draw(
            (174.0, 178.0),
            -0.65 + index as f32 * 0.35,
            34.0,
            6.0,
            night,
            sky,
        );
    }
    let beak = PathBuilder::new()
        .move_to((190.0, 176.0))
        .line_to((246.0, 171.0))
        .line_to((189.0, 191.0))
        .close()
        .detach();
    canvas.draw_path(&beak, &solid(GOLD));
    canvas.draw_path(&beak, &line(solid(night), 1.0));
    let body = PathBuilder::new()
        .move_to((179.0, 284.0))
        .cubic_to((142.0, 250.0), (158.0, 214.0), (161.0, 183.0))
        .arc_to(centered(179.0, 183.0, 36.0, 36.0), 180.0, 180.0, false)
        .cubic_to((200.0, 214.0), (216.0, 250.0), (179.0, 284.0))
        .detach();
    canvas.draw_path(
        &body,
        &linear(&[teal, night], (179.0, 165.0), (179.0, 284.0)),
    );
    canvas.draw_path(&body, &line(solid(opacity(CREAM, 0.9)), 1.0));
    canvas.draw_path(&feather((179.0, 274.0), 0.0, 76.0, 17.0), &solid(CREAM));
    canvas.draw_path(&feather((179.0, 274.0), 0.0, 52.0, 10.0), &solid(coral));
    circle(canvas, 186.5, 179.5, 4.5, &solid(CREAM));
    circle(canvas, 187.0, 179.5, 2.5, &solid(INK));
}

fn write_centered(
    canvas: &Canvas,
    text: &str,
    font: &SystemFont,
    middle: (f32, f32),
    color: Color4f,
) {
    write(canvas, text, font, middle, 0.5, &solid(color));
}

fn serif(size: f32, weight: i32) -> SystemFont {
    SystemFont::new(size)
        .weight(weight)
        .design(FontDesign::Serif)
}

fn lettering(canvas: &Canvas) {
    let name = serif(34.0, 700).tracking(1.0);
    write_centered(canvas, "Halcyon", &name, (179.0, 426.0), CREAM);
    let rank = SystemFont::new(9.5).weight(600).tracking(2.6);
    write_centered(
        canvas,
        "KEEPER OF THE NINTH TIDE",
        &rank,
        (179.0, 447.0),
        GOLD,
    );
    let whisper = serif(11.0, 400).italic();
    let story = "Where she nests, storms forget their names.";
    write_centered(
        canvas,
        story,
        &whisper,
        (179.0, 467.0),
        opacity(CREAM, 0.85),
    );

    circle(canvas, 34.0, 34.0, 19.0, &solid(INK));
    write_centered(canvas, "IX", &serif(17.0, 700), (34.0, 39.5), CREAM);
    circle(canvas, 34.0, 34.0, 16.0, &line(solid(GOLD), 1.0));

    for x in [308.0, 322.0, 336.0] {
        canvas.save();
        canvas.rotate(45.0, Some(Point::new(x, 28.0)));
        canvas.draw_rect(centered(x, 28.0, 7.0, 7.0), &solid(INK));
        canvas.restore();
    }

    let small = SystemFont::new(7.5).weight(700).tracking(1.4);
    write(
        canvas,
        "STILL WATERS",
        &small,
        (24.0, 494.5),
        0.0,
        &solid(INK),
    );
    write(canvas, "09 / 24", &small, (334.0, 494.5), 1.0, &solid(INK));
}

fn back(canvas: &Canvas) {
    let tones = [
        rgb(0.42, 0.36, 0.60),
        rgb(0.07, 0.07, 0.24),
        rgb(0.30, 0.27, 0.52),
        rgb(0.05, 0.05, 0.19),
    ];
    scales(canvas, -2..34, 0.0, tones, 32.0);
    let card = Rect::from_wh(WIDTH, HEIGHT);
    let gold = |alpha: f32, width: f32| line(solid(opacity(GOLD, alpha)), width);
    canvas.draw_rect(card.with_inset((8.0, 8.0)), &line(solid(INK), 16.0));
    canvas.draw_path(
        &rounded(card.with_inset((15.0, 15.0)), [12.0; 4]),
        &gold(1.0, 1.6),
    );
    canvas.draw_path(
        &rounded(card.with_inset((20.0, 20.0)), [9.0; 4]),
        &gold(0.6, 0.8),
    );
    let ring = |radius: f32, paint: Paint| circle(canvas, 179.0, 250.0, radius, &paint);
    ring(107.0, solid(INK));
    ring(103.0, gold(1.0, 2.0));
    ring(95.0, dashed(gold(1.0, 6.0), 1.5, 7.0));
    for index in 0..16 {
        let (length, color) = if index % 2 == 0 {
            (82.0, rgb(0.95, 0.50, 0.42))
        } else {
            (60.0, rgb(0.20, 0.66, 0.70))
        };
        let path = feather((179.0, 250.0), index as f32 / 16.0 * TAU, length, 13.0);
        canvas.draw_path(&path, &solid(color));
        canvas.draw_path(&path, &line(solid(CREAM), 1.0));
    }
    ring(17.0, solid(CREAM));
    ring(13.0, solid(INK));
    ring(6.0, solid(GOLD));
    let title = serif(17.0, 700).tracking(5.0);
    let width = title.resolve("STILL WATERS", f32::INFINITY).width;
    for y in [92.0, 408.0] {
        let plate = capsule(centered(179.0, y, width + 32.0, 35.0));
        canvas.draw_path(&plate, &solid(INK));
        write_centered(canvas, "STILL WATERS", &title, (179.0, y + 5.5), CREAM);
        canvas.draw_path(&plate, &gold(1.0, 1.2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_takes_its_uniforms_and_pictures() {
        let mut stage = skia_safe::surfaces::raster_n32_premul((60, 60)).unwrap();
        let mut scene = FoilCardScene::new();
        assert!(scene.program.is_some());
        scene.show(3);
        let mut fonts = skia_safe::textlayout::FontCollection::new();
        scene.draw(
            &mut CanvasContext {
                canvas: stage.canvas(),
                width: 60.0,
                height: 60.0,
                scale: 1.0,
                fonts: &mut fonts,
            },
            0.05,
        );
        let image = stage.image_snapshot();
        assert_eq!(image.peek_pixels().unwrap().get_color((0, 0)).a(), 255);
    }

    #[test]
    fn the_arrow_keys_start_where_the_pointer_was() {
        let mut scene = FoilCardScene::new();
        scene.point(Some((0.5, 0.0)));
        scene.nudge(1.0, 0.0);
        assert_eq!(scene.key_tilt, Some((0.75, 0.0)));
        scene.point(None);
        assert!(scene.key_tilt.is_some());
        scene.point(Some((0.0, 0.0)));
        assert!(scene.key_tilt.is_none());
    }

    /// Writes the layers to `build/art/bk`, to look at.
    #[test]
    #[ignore]
    fn write_the_art() {
        std::fs::create_dir_all("build/art/bk").unwrap();
        type Layer = (&'static str, fn(&Canvas));
        let layers: [Layer; 7] = [
            ("sky", sky),
            ("sun", sun),
            ("sea", sea),
            ("border", border),
            ("bird", bird),
            ("lettering", lettering),
            ("back", back),
        ];
        for (name, draw) in layers {
            super::super::picture::write_png(
                &picture((WIDTH, HEIGHT), 3.0, draw).unwrap(),
                &format!("build/art/bk/{name}.png"),
            );
        }
    }
}

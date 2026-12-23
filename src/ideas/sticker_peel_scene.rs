use std::f64::consts::PI;
use std::ops::RangeInclusive;

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::ShaderFunction;
use skia_safe::{Image, Matrix, Paint, Rect, Shader};

use super::picture::{Spring, Sprung, levels, picture, unit_sampler};
use super::sticker_art::{NAMES, SIDE, sticker};

/// A place or a direction. The kit has no vector with arithmetic, and `Point` of Skia is only 32 bit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    x: f64,
    y: f64,
}

const fn vec2(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

macro_rules! by_part {
    ($trait:ident, $method:ident, $operator:tt) => {
        impl std::ops::$trait for Vec2 {
            type Output = Self;
            fn $method(self, other: Self) -> Self {
                vec2(self.x $operator other.x, self.y $operator other.y)
            }
        }
    };
}
by_part!(Add, add, +);
by_part!(Sub, sub, -);
by_part!(Mul, mul, *);
by_part!(Div, div, /);

impl std::ops::Mul<f64> for Vec2 {
    type Output = Self;
    fn mul(self, scale: f64) -> Self {
        vec2(self.x * scale, self.y * scale)
    }
}

impl Vec2 {
    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    fn rotated(self, angle: f64) -> Self {
        let (sine, cosine) = angle.sin_cos();
        vec2(
            self.x * cosine - self.y * sine,
            self.x * sine + self.y * cosine,
        )
    }

    fn uniform(self) -> [f32; 2] {
        [self.x as f32, self.y as f32]
    }
}

/// A sheet that rolls over a cylinder lying on it. `s` is the distance along the peel direction: beyond `fold` the sheet
/// is still flat, before it the sheet goes up, over and back. The shader has the same rules.
#[derive(Clone, Copy)]
struct Curl {
    fold: f64,
    radius: f64,
}

impl Curl {
    /// Which part of the raised sheet is seen from above at `s`; `None` beside the cylinder.
    fn raised_source(self, s: f64) -> Option<f64> {
        if s >= self.fold {
            Some(self.fold - PI * self.radius - (s - self.fold))
        } else if s > self.fold - self.radius {
            Some(self.fold - self.radius * (PI - ((self.fold - s) / self.radius).asin()))
        } else {
            None
        }
    }

    /// The fold that brings the part of the sheet at `source` to `target`, on the far side of the cylinder.
    fn fold_bringing(source: f64, target: f64, radius: f64) -> f64 {
        (source + target + PI * radius) / 2.0
    }
}

/// Where a picture is opaque, on a coarse grid.
struct Silhouette {
    opaque: Vec<bool>,
    /// Centres of the opaque cells at the edge; the middle of the picture is (0, 0) and its side 1.
    rim: Vec<Vec2>,
}

impl Silhouette {
    const SIDE: usize = 96;

    fn new(is_opaque: impl Fn(usize, usize) -> bool) -> Self {
        let side = Self::SIDE;
        let opaque: Vec<bool> = (0..side * side)
            .map(|index| is_opaque(index % side, index / side))
            .collect();
        let rim = (0..opaque.len())
            .filter(|&index| {
                let (x, y) = (index % side, index / side);
                let is_inner = x > 0
                    && y > 0
                    && x < side - 1
                    && y < side - 1
                    && opaque[index - 1]
                    && opaque[index + 1]
                    && opaque[index - side]
                    && opaque[index + side];
                opaque[index] && !is_inner
            })
            .map(|index| {
                let middle = |cell: usize| (cell as f64 + 0.5) / side as f64 - 0.5;
                vec2(middle(index % side), middle(index / side))
            })
            .collect();
        Self { opaque, rim }
    }

    fn of(image: &Image) -> Option<Self> {
        let pixels = image.peek_pixels()?;
        let (width, height) = (image.width() as usize, image.height() as usize);
        Some(Self::new(|x, y| {
            let place = (x * width / Self::SIDE, y * height / Self::SIDE);
            pixels.get_color((place.0 as i32, place.1 as i32)).a() > 110
        }))
    }

    fn contains(&self, p: Vec2) -> bool {
        let cell = |at: f64| ((at + 0.5) * Self::SIDE as f64).floor();
        let (x, y) = (cell(p.x), cell(p.y));
        let inside = 0.0..Self::SIDE as f64;
        inside.contains(&x)
            && inside.contains(&y)
            && self.opaque[y as usize * Self::SIDE + x as usize]
    }

    /// The first and last position of the shape along `direction`.
    fn extent(&self, direction: Vec2) -> RangeInclusive<f64> {
        let all = self.rim.iter().map(|place| place.dot(direction));
        let low = all.clone().fold(f64::INFINITY, f64::min);
        let high = all.fold(f64::NEG_INFINITY, f64::max);
        if low <= high { low..=high } else { -0.5..=0.5 }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Grip {
    None,
    /// Still glued. `anchor` is what the hand holds, `start` where the hand came down.
    Peeling {
        anchor: Vec2,
        start: Vec2,
        is_on_flap: bool,
    },
    Held(Vec2),
}

/// Lengths inside a sticker are in its own side, places are fractions of the lid.
#[derive(Clone)]
struct Sticker {
    art: usize,
    home: Vec2,
    home_angle: f64,
    grip: Grip,
    /// How far the sticker is peeled when nobody touches it.
    rest_peel: f64,
    x: Sprung,
    y: Sprung,
    angle: Sprung,
    target: Vec2,
    target_angle: f64,
    direction: Vec2,
    fold: Sprung,
    radius: f64,
    lift: Sprung,
    scale: Sprung,
    /// Goes from 1 to 0 after the sticker lands.
    press: f64,
}

impl Sticker {
    fn new(art: usize, home: Vec2, angle: f64) -> Self {
        Self {
            art,
            home,
            home_angle: angle,
            grip: Grip::None,
            rest_peel: 0.0,
            x: Sprung::at(home.x),
            y: Sprung::at(home.y),
            angle: Sprung::at(angle),
            target: home,
            target_angle: angle,
            direction: vec2(-1.0, 0.0),
            fold: Sprung::at(-1.0),
            radius: 0.0,
            lift: Sprung::at(0.0),
            scale: Sprung::at(1.0),
            press: 0.0,
        }
    }

    fn is_held(&self) -> bool {
        matches!(self.grip, Grip::Held(_))
    }
}

/// The topmost sticker under a point, the part of it that is there, and whether that part is folded over.
struct Found {
    index: usize,
    part: Vec2,
    is_on_flap: bool,
}

pub struct StickerPeelScene {
    /// The art of the chosen sticker.
    pub selection: usize,
    /// Whether the selected sticker is off the lid and waits for the arrow keys or the pointer.
    is_holding: bool,
    pub reduce_motion: bool,
    pub is_dark: bool,
    hand: Vec2,
    gaze: Vec2,
    dragged: Option<usize>,
    has_missed: bool,
    time: f64,
    view: Vec2,
    lid: Option<ShaderFunction>,
    vinyl: Option<ShaderFunction>,
    /// Every picture and its smaller copies, as children of the shader.
    pictures: Vec<Vec<Shader>>,
    silhouettes: Vec<Silhouette>,
    /// From the bottom of the pile to the top.
    stickers: Vec<Sticker>,
}

impl StickerPeelScene {
    pub fn new() -> Self {
        let program = |source: &str| {
            ShaderFunction::new(source)
                .inspect_err(|error| eprintln!("the stickers do not compile: {error}"))
                .ok()
        };
        let mut patch = Sticker::new(2, vec2(0.80, 0.74), -0.1);
        patch.rest_peel = 0.47;
        patch.direction = vec2(-0.84, 0.54);
        let mut scene = Self {
            selection: 0,
            is_holding: false,
            reduce_motion: false,
            is_dark: false,
            hand: vec2(0.0, 0.0),
            gaze: vec2(0.35, 0.2),
            dragged: None,
            has_missed: false,
            time: 0.0,
            view: vec2(1000.0, 600.0),
            lid: program(LID),
            vinyl: program(VINYL),
            pictures: Vec::new(),
            silhouettes: Vec::new(),
            stickers: vec![
                Sticker::new(3, vec2(0.16, 0.27), 0.14),
                Sticker::new(1, vec2(0.34, 0.68), -0.12),
                Sticker::new(6, vec2(0.12, 0.76), 0.2),
                Sticker::new(5, vec2(0.63, 0.25), 0.07),
                Sticker::new(4, vec2(0.88, 0.30), 0.16),
                patch,
                Sticker::new(0, vec2(0.385, 0.36), -0.06),
            ],
        };
        scene.print();
        scene
    }

    fn print(&mut self) -> Option<()> {
        let side = SIDE as f32;
        for art in 0..NAMES.len() {
            let image = picture((side, side), 3.0, |canvas| sticker(canvas, art))?;
            self.silhouettes.push(Silhouette::of(&image)?);
            let copies = levels(image, LEVELS);
            self.pictures
                .push(copies.iter().map(unit_sampler).collect::<Option<_>>()?);
        }
        Some(())
    }

    pub fn is_holding(&self) -> bool {
        self.is_holding
    }

    // Layout.

    fn margin(&self) -> f64 {
        (self.view.x.min(self.view.y) * 0.05).min(26.0)
    }

    fn lid_origin(&self) -> Vec2 {
        vec2(self.margin(), self.margin())
    }

    fn lid_size(&self) -> Vec2 {
        let size = self.view - self.lid_origin() * 2.0;
        vec2(size.x.max(1.0), size.y.max(1.0))
    }

    /// The side of a sticker's picture, in points.
    fn side(&self) -> f64 {
        let lid = self.lid_size();
        ((lid.x * lid.y).sqrt() * 0.30)
            .min(lid.x * 0.27)
            .clamp(80.0, 250.0)
    }

    fn center(&self, sticker: &Sticker) -> Vec2 {
        self.lid_origin() + vec2(sticker.x.value, sticker.y.value) * self.lid_size()
    }

    fn local(&self, point: Vec2, sticker: &Sticker) -> Vec2 {
        (point - self.center(sticker)).rotated(-sticker.angle.value) * (1.0 / self.side())
    }

    // Hands.

    pub fn look(&mut self, point: bk::gesture::Point) {
        self.gaze = on_stage(point) / self.view;
    }

    pub fn has_sticker(&self, point: bk::gesture::Point) -> bool {
        self.find(on_stage(point)).is_some()
    }

    fn find(&self, point: Vec2) -> Option<Found> {
        self.stickers
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, sticker)| {
                let shape = self.silhouettes.get(sticker.art)?;
                let p = self.local(point, sticker);
                let s = p.dot(sticker.direction);
                let curl = Curl {
                    fold: sticker.fold.value,
                    radius: sticker.radius,
                };
                if let Some(source) = curl.raised_source(s) {
                    let part = p + sticker.direction * (source - s);
                    if shape.contains(part) {
                        return Some(Found {
                            index,
                            part,
                            is_on_flap: true,
                        });
                    }
                }
                (s >= curl.fold && shape.contains(p)).then_some(Found {
                    index,
                    part: p,
                    is_on_flap: false,
                })
            })
    }

    pub fn drag(&mut self, start: bk::gesture::Point, now: bk::gesture::Point) {
        self.hand = on_stage(now);
        self.look(now);
        if self.dragged.is_some() || self.has_missed {
            return;
        }
        let origin = on_stage(start);
        let Some(found) = self.find(origin) else {
            self.has_missed = true;
            return;
        };
        // One sticker in hand at a time.
        if self.is_holding && !self.stickers[found.index].is_held() {
            self.put_down();
        }
        let mut sticker = self.stickers.remove(found.index);
        self.selection = sticker.art;
        if sticker.is_held() {
            sticker.grip = Grip::Held(found.part);
        } else {
            let reach = found.part.length();
            if !found.is_on_flap && reach > 0.02 {
                sticker.direction = found.part * (-1.0 / reach);
                sticker.fold = Sprung::at(*self.extent(&sticker).start());
            }
            sticker.grip = Grip::Peeling {
                anchor: found.part,
                start: self.local(origin, &sticker),
                is_on_flap: found.is_on_flap,
            };
        }
        self.dragged = Some(self.stickers.len());
        self.stickers.push(sticker);
    }

    pub fn release(&mut self) {
        self.has_missed = false;
        let Some(index) = self.dragged.take() else {
            return;
        };
        if self.stickers[index].is_held() {
            self.put_down();
        } else {
            self.stickers[index].grip = Grip::None;
        }
        self.stickers[index].rest_peel = 0.0;
    }

    pub fn toggle_peel(&mut self) {
        if self.dragged.is_some() {
            return;
        }
        if self.is_holding {
            return self.put_down();
        }
        let chosen = |sticker: &Sticker| sticker.art == self.selection;
        let Some(index) = self.stickers.iter().position(chosen) else {
            return;
        };
        let mut sticker = self.stickers.remove(index);
        sticker.rest_peel = 0.0;
        sticker.grip = Grip::Held(vec2(0.0, 0.0));
        sticker.target.y -= 0.03;
        self.stickers.push(sticker);
        self.is_holding = true;
    }

    pub fn move_held(&mut self, right: f64, down: f64) {
        let step = vec2(right, down) * 28.0 / self.lid_size();
        if self.dragged.is_none()
            && let Some(sticker) = self.stickers.iter_mut().rfind(|sticker| sticker.is_held())
        {
            sticker.target = on_lid(sticker.target + step);
        }
    }

    fn put_down(&mut self) {
        for sticker in self.stickers.iter_mut().filter(|sticker| sticker.is_held()) {
            sticker.grip = Grip::None;
            sticker.target = on_lid(sticker.target);
            sticker.target_angle = sticker.angle.value;
        }
        self.is_holding = false;
    }

    pub fn tidy_up(&mut self) {
        if self.dragged.is_some() {
            return;
        }
        self.put_down();
        for sticker in &mut self.stickers {
            sticker.target = sticker.home;
            sticker.target_angle = sticker.home_angle;
            sticker.rest_peel = 0.0;
        }
    }

    fn extent(&self, sticker: &Sticker) -> RangeInclusive<f64> {
        self.silhouettes
            .get(sticker.art)
            .map_or(-0.5..=0.5, |shape| shape.extent(sticker.direction))
    }

    // Motion.

    fn advance(&mut self, index: usize, delta: f64) {
        let spring = |duration, bounce| Spring { duration, bounce };
        let mut sticker = self.stickers[index].clone();
        let lid = self.lid_size();
        let mut range = self.extent(&sticker);
        let within = |range: &RangeInclusive<f64>, part: f64| {
            range.start() + (range.end() - range.start()) * part
        };
        let mut fold_target = range.start() - 0.03;
        let mut fold_spring = spring(0.42, 0.0);
        let mut is_up = false;

        match sticker.grip {
            Grip::None => {
                if sticker.rest_peel > 0.0 {
                    let breath = if self.reduce_motion {
                        0.0
                    } else {
                        0.05 * (self.time * 1.5).sin() + 0.02 * (self.time * 2.7).sin()
                    };
                    fold_target = within(&range, sticker.rest_peel + breath);
                    fold_spring = spring(0.7, 0.0);
                }
            }
            Grip::Peeling {
                anchor,
                start,
                is_on_flap,
            } => {
                let now = self.local(self.hand, &sticker);
                let mut pull = now - if is_on_flap { anchor } else { start };
                let distance = pull.length();
                // Pulling away from the sticker still lifts the edge that was grabbed.
                let inward = if anchor.length() > 0.02 {
                    anchor * (-1.0 / anchor.length())
                } else {
                    sticker.direction
                };
                pull = pull - inward * pull.dot(inward).min(0.0);
                let wish = pull + inward * 0.05;
                if distance > 0.01 && wish.length() > 0.001 {
                    let turned = sticker.direction
                        + (wish * (1.0 / wish.length()) - sticker.direction)
                            * (1.0 - (-delta * 14.0).exp());
                    if turned.length() > 0.05 {
                        sticker.direction = turned * (1.0 / turned.length());
                    }
                }
                range = self.extent(&sticker);
                // From the flat side the edge comes along, so the grabbed spot does not have to jump.
                let source = if is_on_flap {
                    anchor.dot(sticker.direction)
                } else {
                    *range.start()
                };
                fold_target = Curl::fold_bringing(source, source + distance, sticker.radius)
                    .max(range.start() - 0.03);
                fold_spring = spring(0.16, 0.0);
                if sticker.fold.value > within(&range, 0.6) {
                    sticker.grip = Grip::Held(anchor);
                    self.is_holding = true;
                }
            }
            Grip::Held(anchor) => {
                is_up = true;
                if self.dragged == Some(index) {
                    let reach =
                        (anchor * self.side()).rotated(sticker.angle.value) * sticker.scale.value;
                    sticker.target = (self.hand - reach - self.lid_origin()) / lid;
                }
                let speed = (vec2(sticker.x.velocity, sticker.y.velocity) * lid).length();
                let flutter = if self.reduce_motion {
                    0.0
                } else {
                    0.012 * (self.time * 3.1).sin()
                };
                fold_target = within(&range, 0.13 + (speed / 2600.0).min(0.16) + flutter);
            }
        }

        sticker.fold.move_to(fold_target, fold_spring, delta);
        // A short flap cannot go all the way around, so the cylinder grows with it.
        sticker.radius = ((sticker.fold.value - range.start()).max(0.0) * 0.42 + 0.004).min(0.085);

        let follow = if is_up {
            spring(0.24, 0.18)
        } else {
            spring(0.5, 0.1)
        };
        sticker.x.move_to(sticker.target.x, follow, delta);
        sticker.y.move_to(sticker.target.y, follow, delta);
        // It hangs from the hand, so moving sideways makes it swing.
        let swing = if is_up && !self.reduce_motion {
            (sticker.x.velocity * lid.x * 0.00028).clamp(-0.4, 0.4)
        } else {
            0.0
        };
        let hang = sticker.target_angle + swing;
        sticker.angle.move_to(hang, spring(0.55, 0.35), delta);

        let was_up = sticker.lift.value > 0.12;
        let (height, rise) = if is_up { (1.0, 0.35) } else { (0.0, 0.26) };
        sticker.lift.move_to(height, spring(rise, 0.0), delta);
        if was_up && !is_up && sticker.lift.value <= 0.12 && !self.reduce_motion {
            sticker.press = 1.0;
            sticker.scale.velocity -= 1.6;
        }
        sticker.press = (sticker.press - delta * 1.7).max(0.0);
        let size = if is_up { 1.07 } else { 1.0 };
        sticker.scale.move_to(size, spring(0.34, 0.4), delta);
        self.stickers[index] = sticker;
    }

    fn vinyl(&self, sticker: &Sticker, scale: f64) -> Option<Shader> {
        let pictures = self.pictures.get(sticker.art)?;
        let pixel = 1.0 / (self.side() * sticker.scale.value * scale);
        // The level of a texture that Metal would read: the copies above and below it, and how far between them.
        let level = |lod: f64| {
            let lod = lod.clamp(0.0, (LEVELS - 1) as f64);
            let low = (lod as usize).min(LEVELS - 2);
            ([low, low + 1], (lod - low as f64) as f32)
        };
        let blurred = |blur: f64| level((blur * 512.0 * 0.55).log2());
        let blur = 0.008 + sticker.lift.value * 0.075;
        let flap_blur = 0.012 + sticker.radius * 0.85;
        let (sharp, sharp_part) = level((pixel * 510.0).log2());
        let (soft, soft_part) = blurred(blur);
        let (flap, flap_part) = blurred(flap_blur);
        let children = [sharp, soft, flap]
            .into_iter()
            .flatten()
            .chain([1, 2, 3])
            .map(|index| pictures[index].clone())
            .collect::<Vec<_>>();
        self.vinyl.as_ref()?.shader(
            &[
                ("direction", &sticker.direction.uniform()),
                ("gaze", &self.gaze.uniform()),
                ("angle", &[sticker.angle.value as f32]),
                ("fold", &[sticker.fold.value as f32]),
                ("radius", &[sticker.radius as f32]),
                ("lift", &[sticker.lift.value as f32]),
                ("press", &[sticker.press as f32]),
                ("dark", &[if self.is_dark { 1.0 } else { 0.0 }]),
                ("pixel", &[pixel as f32]),
                ("blurs", &[blur as f32, flap_blur as f32]),
                ("parts", &[sharp_part, soft_part, flap_part]),
            ],
            &children,
        )
    }
}

fn on_stage(point: bk::gesture::Point) -> Vec2 {
    vec2(f64::from(point.0), f64::from(point.1))
}

fn on_lid(place: Vec2) -> Vec2 {
    vec2(place.x.clamp(0.05, 0.95), place.y.clamp(0.06, 0.94))
}

impl Drawing for StickerPeelScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.view = vec2(
            f64::from(context.width).max(1.0),
            f64::from(context.height).max(1.0),
        );
        self.time += f64::from(delta);
        for index in 0..self.stickers.len() {
            self.advance(index, delta.into());
        }
        let canvas = context.canvas;
        let mut paint = Paint::default();
        paint.set_shader(self.lid.as_ref().and_then(|lid| {
            lid.shader(
                &[
                    ("size", &self.view.uniform()),
                    ("origin", &self.lid_origin().uniform()),
                    ("gaze", &self.gaze.uniform()),
                    ("scale", &[context.scale]),
                    ("dark", &[if self.is_dark { 1.0 } else { 0.0 }]),
                ],
                &[],
            )
        }));
        if paint.shader().is_some() {
            canvas.draw_rect(Rect::from_wh(context.width, context.height), &paint);
        }
        for sticker in &self.stickers {
            let Some(shader) = self.vinyl(sticker, context.scale.into()) else {
                continue;
            };
            paint.set_shader(shader);
            let (center, side) = (self.center(sticker), self.side() * sticker.scale.value);
            let mut place = Matrix::translate((center.x as f32, center.y as f32));
            place.pre_rotate(sticker.angle.value.to_degrees() as f32, None);
            place.pre_scale((side as f32, side as f32), None);
            canvas.save();
            canvas.concat(&place);
            // Room for the flap, which can reach past the far edge, and for the shadow.
            canvas.draw_rect(Rect::new(-1.15, -1.15, 1.15, 1.15), &paint);
            canvas.restore();
        }
    }
}

/// The copies of a picture: from 510 pixels a side down to 7.
const LEVELS: usize = 7;

const LID: &str = r#"
uniform float2 size, origin, gaze;
uniform float scale, dark;

float grain(float2 p) { p = fract(p * float2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float box(float2 p, float2 middle, float r) {
    float2 q = abs(p) - middle + r;
    return length(max(q, float2(0))) + min(max(q.x, q.y), 0.0) - r;
}

// A bead-blasted metal lid on a desk.
half4 main(float2 p) {
    float2 uv = p / size, middle = size / 2.0 - origin;
    float d = box(p - size / 2.0, middle, 24.0);
    float3 desk = mix(mix(float3(0.93, 0.80, 0.66), float3(0.80, 0.62, 0.48), uv.y),
                      mix(float3(0.20, 0.13, 0.13), float3(0.09, 0.06, 0.08), uv.y), dark);
    desk *= 1.0 + 0.035 * sin(p.y * 0.35 + 3.0 * sin(p.x * 0.006 + p.y * 0.01));
    float under = box(p - size / 2.0 - float2(4, 9), middle, 26.0);
    desk *= 1.0 - 0.5 * (1.0 - smoothstep(-8.0, 16.0, under));

    float2 q = p - size * mix(float2(0.3, 0.05), gaze, 0.35);
    float sheen = exp(-dot(q, q) / (0.22 * dot(size, size)));
    float band = 0.5 + 0.5 * sin((uv.x * 0.9 + uv.y * 0.5 + gaze.x * 0.15) * 5.5);
    float3 metal = mix(mix(float3(0.66, 0.70, 0.78), float3(0.90, 0.92, 0.96), sheen * 0.75 + band * 0.2),
                       mix(float3(0.095, 0.115, 0.185), float3(0.245, 0.285, 0.410), sheen * 0.8 + band * 0.15), dark);
    metal += (grain(floor(p * scale)) - 0.5) * mix(0.035, 0.022, dark);
    float rim = 1.0 - smoothstep(0.0, 2.2, abs(d + 1.4));
    metal += rim * mix(0.05, 0.40, saturate(0.5 - (p.y / size.y - 0.5) * 1.2)) * mix(0.8, 0.45, dark);
    return half4(half3(mix(metal, desk, smoothstep(-0.6, 0.6, d))), 1);
}
"#;

const VINYL: &str = r#"
uniform float2 direction, gaze;
uniform float angle, fold, radius, lift, press, dark, pixel;
uniform float2 blurs;
uniform float3 parts;
// Two neighbouring copies of the picture for each sharpness that changes, and three that do not.
uniform shader sharpLow, sharpHigh, softLow, softHigh, flapLow, flapHigh, copy1, copy2, copy3;

const float halfTurn = 3.14159265;

float2 turn(float2 p, float a) { return float2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)); }

// Same rules as `Curl`. x: the part of the sheet seen there, y: how far around it is.
float2 raised(float s) {
    if (s >= fold) return float2(fold - halfTurn * radius - (s - fold), halfTurn);
    float around = halfTurn - asin(clamp((fold - s) / radius, 0.0, 1.0));
    return float2(fold - radius * around, around);
}
float4 sharp(float2 at) { return mix(sharpLow.eval(at), sharpHigh.eval(at), parts.x); }
float4 soft(float2 at) { return mix(softLow.eval(at), softHigh.eval(at), parts.y); }
float4 softFlap(float2 at) { return mix(flapLow.eval(at), flapHigh.eval(at), parts.z); }

float2 tap(int i, float blur) {
    return blur * sqrt((float(i) + 0.5) / 12.0) * float2(cos(float(i) * 2.4), sin(float(i) * 2.4));
}
// A soft shadow: a few taps on a disc, each from a smaller copy of the picture.
float wholeShadow(float2 p) {
    float sum = 0.0;
    for (int i = 0; i < 12; i++) {
        float2 q = p + tap(i, blurs.x);
        float s = dot(q, direction);
        float a = s < fold - radius ? 0.0 : soft(q + direction * (raised(s).x - s) + 0.5).a;
        sum += max(a, s < fold ? 0.0 : soft(q + 0.5).a);
    }
    return sum / 12.0;
}
float flapShadow(float2 p) {
    float sum = 0.0;
    for (int i = 0; i < 12; i++) {
        float2 q = p + tap(i, blurs.y);
        float s = dot(q, direction);
        sum += s < fold - radius ? 0.0 : softFlap(q + direction * (raised(s).x - s) + 0.5).a;
    }
    return sum / 12.0;
}

half4 main(float2 p) {
    float2 d = direction;
    float s = dot(p, d), r = radius;
    float2 light = turn(float2(0.45, 0.89), -angle);  // Where shadows fall.
    float darkness = mix(0.30, 0.55, dark);

    // The shadow of everything on the lid: thin when stuck, wide when in hand.
    float rise = 0.006 + lift * 0.10;
    float shadow = wholeShadow(p - light * rise) * mix(darkness * 1.25, darkness, lift);
    // The flap stands higher than the rest and throws its own.
    float ofFlap = flapShadow(p - light * r * 1.1) * smoothstep(0.0, 0.05, r);
    float4 color = float4(0, 0, 0, 1.0 - (1.0 - shadow) * (1.0 - ofFlap * darkness * 1.15));

    // Shared by both sides of the glossy vinyl.
    float shine = dot(turn(p, angle), float2(0.77, 0.64)) + (gaze.x - 0.5) * 0.55 - 0.12;
    float gloss = exp(-shine * shine * 90.0) + 0.5 * exp(-(shine - 0.17) * (shine - 0.17) * 900.0);

    // Still flat.
    if (s >= fold) {
        float4 c = sharp(p + 0.5);
        float2 e = turn(float2(0.006, 0.009), -angle);
        float bevel = mix(copy1.eval(p + 0.5 + e), copy2.eval(p + 0.5 + e), 0.5).a
            - mix(copy1.eval(p + 0.5 - e), copy2.eval(p + 0.5 - e), 0.5).a;
        float3 ink = c.rgb * (1.0 - 0.62 * ofFlap) + c.a * (gloss * 0.13 + bevel * 0.16);
        float ring = length(p) - (1.0 - press) * 0.75;
        ink += c.a * press * 0.55 * exp(-ring * ring * 160.0);
        color = color * (1.0 - c.a) + float4(ink, c.a);
    } else if (s > fold - r) {
        // Bending up: the print faces the cylinder's far side and turns away from us.
        float t = (fold - s) / r;
        float around = asin(clamp(t, 0.0, 1.0));
        float4 c = sharp(p + d * (fold - r * around - s) + 0.5);
        c *= smoothstep(0.0, pixel * 1.5, s - fold + r);
        color = color * (1.0 - c.a) + float4(c.rgb * (1.0 - 0.62 * ofFlap) * mix(1.0, 0.45, smoothstep(0.0, 0.8, t)), c.a);
    }
    // Over the top and back: the white underside.
    if (s > fold - r) {
        float2 at = raised(s);
        float2 source = p + d * (at.x - s) + 0.5;
        float a = sharp(source).a * smoothstep(0.0, pixel * 1.5, s - fold + r);
        float side = dot(d, turn(float2(-0.45, -0.89), -angle));  // Does the bend face the lamp?
        float beyond = max(0.0, s - fold);
        float crest = (at.y - 2.45) / 0.30;
        float shade = 0.955 - 0.34 * pow(saturate((halfTurn - at.y) / 1.571), 2.2) * (1.0 + 0.45 * side)
            - 0.09 * smoothstep(0.0, 0.5, beyond) + 0.10 * exp(-crest * crest);
        float3 back = float3(0.985, 0.980, 0.965) * shade;
        // The print shows through a little, as on thin vinyl.
        float4 ghost = mix(copy2.eval(source), copy3.eval(source), 0.5);
        back = mix(back, back * (ghost.rgb / max(ghost.a, 0.01)), 0.10);
        back += gloss * 0.07;
        back -= 0.16 * saturate(copy1.eval(source).a - copy1.eval(source - d * 0.007).a);
        color = color * (1.0 - a) + float4(saturate(back) * a, a);
    }
    // Premultiplied: no channel can be more than the alpha.
    return half4(min(color.rgb, float3(color.a)), color.a);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(scene: &mut StickerPeelScene, count: usize) {
        for _ in 0..count {
            scene.time += 1.0 / 60.0;
            for index in 0..scene.stickers.len() {
                scene.advance(index, 1.0 / 60.0);
            }
        }
    }

    fn shot(scene: &mut StickerPeelScene, name: &str) {
        let mut stage = skia_safe::surfaces::raster_n32_premul((770, 668)).unwrap();
        scene.draw(
            &mut CanvasContext {
                canvas: stage.canvas(),
                width: 770.0,
                height: 668.0,
                scale: 1.0,
                fonts: &mut skia_safe::textlayout::FontCollection::new(),
            },
            0.0,
        );
        std::fs::create_dir_all("build/art/bk").unwrap();
        super::super::picture::write_png(
            &stage.image_snapshot(),
            &format!("build/art/bk/{name}.png"),
        );
    }

    #[test]
    fn a_pulled_sticker_lets_go_and_stays_where_it_is_dropped() {
        let mut scene = StickerPeelScene::new();
        assert!(scene.lid.is_some() && scene.vinyl.is_some());
        frames(&mut scene, 60);
        // The left edge of the planet's ring.
        let planet = scene.stickers.last().unwrap().clone();
        let middle = scene.center(&planet);
        let start = ((middle.x - scene.side() * 0.3) as f32, middle.y as f32);
        assert!(scene.has_sticker(start));
        scene.drag(start, start);
        for step in 0..60 {
            scene.drag(start, (start.0 + step as f32 * 5.0, start.1));
            frames(&mut scene, 1);
        }
        assert!(scene.is_holding() && scene.selection == 0);
        frames(&mut scene, 60);
        scene.release();
        assert!(!scene.is_holding());
        frames(&mut scene, 120);
        let dropped = scene.center(scene.stickers.last().unwrap());
        assert!((dropped.x - middle.x - 295.0).abs() < 12.0, "{dropped:?}");
        scene.tidy_up();
        frames(&mut scene, 200);
        let home = scene.center(scene.stickers.last().unwrap());
        assert!((home - middle).length() < 0.5);
    }

    #[test]
    fn a_press_on_the_lid_grabs_nothing_until_release() {
        let mut scene = StickerPeelScene::new();
        scene.drag((4.0, 4.0), (160.0, 180.0));
        assert!(scene.dragged.is_none() && scene.has_missed);
        scene.release();
        assert!(!scene.has_missed);
    }

    #[test]
    fn the_keys_lift_move_and_stick() {
        let mut scene = StickerPeelScene::new();
        scene.selection = 1;
        scene.toggle_peel();
        assert!(scene.is_holding());
        let before = scene.stickers.last().unwrap().target;
        scene.move_held(1.0, 0.0);
        let after = scene.stickers.last().unwrap();
        assert!(after.art == 1 && after.target.x > before.x);
        scene.toggle_peel();
        assert!(!scene.is_holding());
    }

    /// Writes the stickers and some moments of a peel to `build/art/bk`, to look at.
    #[test]
    #[ignore]
    fn write_the_moments() {
        std::fs::create_dir_all("build/art/bk").unwrap();
        for art in 0..NAMES.len() {
            let image = picture((SIDE as f32, SIDE as f32), 3.0, |canvas| {
                sticker(canvas, art)
            })
            .unwrap();
            super::super::picture::write_png(&image, &format!("build/art/bk/sticker{art}.png"));
        }
        let mut scene = StickerPeelScene::new();
        frames(&mut scene, 200);
        shot(&mut scene, "rest");
        let bubble = scene
            .stickers
            .iter()
            .find(|sticker| sticker.art == 5)
            .unwrap()
            .clone();
        let middle = scene.center(&bubble);
        let start = ((middle.x + scene.side() * 0.35) as f32, middle.y as f32);
        for step in 0..20 {
            scene.drag(
                start,
                (start.0 - step as f32 * 5.0, start.1 + step as f32 * 2.0),
            );
            frames(&mut scene, 1);
        }
        shot(&mut scene, "peeling");
        for step in 20..60 {
            scene.drag(
                start,
                (start.0 - step as f32 * 5.0, start.1 + step as f32 * 5.0),
            );
            frames(&mut scene, 1);
        }
        shot(&mut scene, "held");
        frames(&mut scene, 40);
        scene.release();
        frames(&mut scene, 14);
        shot(&mut scene, "landed");
    }
}

//! Full pages that pour over each other: the waves, their springs and the four pages they carry.

use std::f64::consts::PI;
use std::time::{SystemTime, UNIX_EPOCH};

use bk::canvas::CanvasContext;
use bk::prelude::{ImageScale, SymbolWeight};
use skia_safe::{
    AlphaType, Canvas, ClipOp, Color4f, ColorType, FilterMode, Image, ImageInfo, Matrix, Paint,
    Path, PathBuilder, Point, RRect, Rect, TileMode, paint,
};

use super::picture::{Spring, Sprung, circle, line, linear, opacity, rgb, solid};
use super::text_block::TextLook;
use crate::gpu::{Drawing, raw_sampler};
use crate::symbols;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Leading,
    Trailing,
}

impl Side {
    /// The sign of a drag that pulls this wave in.
    fn inward(self) -> f64 {
        match self {
            Self::Leading => 1.0,
            Self::Trailing => -1.0,
        }
    }
}

/// The outline of the liquid for one progress value. Distances are measured from the wave's own edge.
struct Wave {
    /// The straight part.
    ledge: f64,
    /// How far the bulge comes out of it.
    reach: f64,
    /// Half the height of the bulge.
    spread: f64,
}

const HIDDEN: f64 = -1.0;
const REST_LEDGE: f64 = 14.0;
const REST_REACH: f64 = 46.0;

impl Wave {
    fn new(progress: f64, width: f64, height: f64) -> Self {
        if progress <= 0.0 {
            // Below zero it sinks into the edge; at -1 nothing is left.
            let rest = (1.0 + progress).max(0.0);
            return Self {
                ledge: REST_LEDGE * rest,
                reach: REST_REACH * rest,
                spread: 88.0,
            };
        }
        let late = ease((progress - 0.18) / 0.72);
        let peak = REST_REACH + (width * 0.62 - REST_REACH) * ease(progress / 0.5);
        // After the middle the bulge dies out in a damped swing.
        let after = ((progress - 0.5) / 0.5).max(0.0);
        Self {
            ledge: REST_LEDGE + (width + 24.0 - REST_LEDGE) * late,
            reach: peak * (-3.2 * after).exp() * (after * 4.4).cos(),
            spread: 88.0 + (height * 0.85 - 88.0) * ease(progress / 0.65),
        }
    }

    fn tip(&self) -> f64 {
        self.ledge + self.reach
    }

    /// Distance from the edge at a height `offset` from the middle of the bulge.
    fn depth(&self, offset: f64) -> f64 {
        let t = offset.abs() / self.spread;
        if t >= 1.0 {
            return self.ledge;
        }
        // A cosine bell, sharpened so that the foot is long and the head round.
        let bell = 0.5 + 0.5 * (PI * t).cos();
        self.ledge + self.reach * bell * (0.45 + 0.55 * bell)
    }

    /// The progress whose tip lies `distance` further in than at rest.
    fn progress_reaching(distance: f64, width: f64) -> f64 {
        if distance <= 0.0 {
            return (distance / 300.0).max(-0.4);
        }
        let goal = REST_LEDGE + REST_REACH + distance;
        // The tip only moves inward up to here, so halving finds it.
        let (mut low, mut high) = (0.0, 0.5);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            if Self::new(middle, width, 1.0).tip() < goal {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The breathing: strongest at rest, gone once the wave is on its way.
fn swell(phase: f64, progress: f64) -> f64 {
    8.0 * phase.sin() * (1.0 - progress.abs() * 4.0).max(0.0)
}

/// `lead` is the extra reach of the bulge, for the layer that runs ahead.
fn outline(side: Side, pull: &Pull, phase: f64, lead: f64, (width, height): (f64, f64)) -> Path {
    let progress = pull.progress.value;
    let mut wave = Wave::new(progress, width, height);
    wave.reach += swell(phase, progress);
    if progress > HIDDEN {
        wave.reach += lead * (1.0 - progress * 0.6).max(0.0) * (1.0 + progress).min(1.0);
    }
    let middle = pull.center_y.value * height;
    let point = |depth: f64, y: f64| {
        let x = match side {
            Side::Leading => depth,
            Side::Trailing => width - depth,
        };
        Point::new(x as f32, y as f32)
    };
    const STEPS: i32 = 90;
    let mut path = PathBuilder::new();
    path.move_to(point(-60.0, 0.0));
    for step in 0..=STEPS {
        let y = height * f64::from(step) / f64::from(STEPS);
        // A small ripple along the edge keeps the straight part alive.
        let ripple = 1.6 * (y * 0.021 + phase * 1.3).sin() * (1.0 - progress.abs() * 2.0).max(0.0);
        path.line_to(point(wave.depth(y - middle) + ripple, y));
    }
    path.line_to(point(-60.0, height));
    path.close().detach()
}

/// `Animation.interactiveSpring(duration: 0.12)`.
const FOLLOW: Spring = Spring {
    duration: 0.12,
    bounce: 0.14,
};
const FALL_BACK: Spring = Spring {
    duration: 0.65,
    bounce: 0.5,
};
const POUR: Spring = Spring {
    duration: TURN,
    bounce: 0.0,
};
const ARRIVE: Spring = Spring {
    duration: 0.7,
    bounce: 0.45,
};
/// Seconds until a turned page is the real one.
pub const TURN: f64 = 0.75;

/// How far one wave has come in: 0 at rest, 1 when it covers the stage, below 0 when it hides.
struct Pull {
    progress: Sprung,
    goal: f64,
    spring: Spring,
    /// Middle of the bulge as a part of the height.
    center_y: Sprung,
    center_goal: f64,
}

impl Pull {
    fn new(center_y: f64) -> Self {
        Self {
            progress: Sprung::at(0.0),
            goal: 0.0,
            spring: FOLLOW,
            center_y: Sprung::at(center_y),
            center_goal: center_y,
        }
    }

    fn go(&mut self, goal: f64, spring: Spring) {
        (self.goal, self.spring) = (goal, spring);
    }

    fn stand(&mut self, progress: f64) {
        self.progress = Sprung::at(progress);
        self.goal = progress;
    }

    fn advance(&mut self, delta: f64) {
        self.progress.move_to(self.goal, self.spring, delta);
        self.center_y.move_to(self.center_goal, FOLLOW, delta);
    }
}

pub struct LiquidSwipeScene {
    pub index: usize,
    /// Reduce Motion: no breathing, and pages change without the wave's run.
    pub is_still: bool,
    leading: Pull,
    trailing: Pull,
    /// The side whose wave is on top.
    active: Side,
    is_dragging: bool,
    is_turning: bool,
    pictures: [Option<Image>; PLACES.len()],
    /// The size in points and the scale of `pictures`.
    pictured: (f32, f32, f32),
}

impl LiquidSwipeScene {
    pub fn new() -> Self {
        Self {
            index: 0,
            is_still: false,
            leading: Pull::new(0.72),
            trailing: Pull::new(0.52),
            active: Side::Trailing,
            is_dragging: false,
            is_turning: false,
            pictures: Default::default(),
            pictured: (0.0, 0.0, 0.0),
        }
    }

    fn neighbor(&self, side: Side) -> usize {
        let step = match side {
            Side::Leading => PLACES.len() - 1,
            Side::Trailing => 1,
        };
        (self.index + step) % PLACES.len()
    }

    fn pull(&self, side: Side) -> &Pull {
        match side {
            Side::Leading => &self.leading,
            Side::Trailing => &self.trailing,
        }
    }

    fn pull_mut(&mut self, side: Side) -> &mut Pull {
        match side {
            Side::Leading => &mut self.leading,
            Side::Trailing => &mut self.trailing,
        }
    }

    /// The pointer went from `start` to `location` with the button down.
    pub fn drag(&mut self, start: Point, location: Point, (width, height): (f32, f32)) {
        if self.is_turning {
            return;
        }
        let way = location.x - start.x;
        if !self.is_dragging {
            self.is_dragging = true;
            // The edge decides; from the middle, the direction does.
            self.active = if start.x > width * 0.8 {
                Side::Trailing
            } else if start.x < width * 0.2 {
                Side::Leading
            } else if way < 0.0 {
                Side::Trailing
            } else {
                Side::Leading
            };
        }
        let distance = self.active.inward() * f64::from(way);
        let progress = Wave::progress_reaching(distance, width.into());
        let pull = self.pull_mut(self.active);
        // The spring only smooths the height; it closes in on the pointer in a few frames.
        pull.go(progress, FOLLOW);
        pull.center_goal = f64::from(location.y / height.max(1.0)).clamp(0.05, 0.95);
    }

    /// The end of a drag at `speed` points a second. True when the page turns: call [`Self::land`] after [`TURN`].
    pub fn release(&mut self, speed: f32, width: f32) -> bool {
        if !std::mem::take(&mut self.is_dragging) {
            return false;
        }
        let speed = self.active.inward() * f64::from(speed / width.max(1.0));
        // Where the hand would come to rest decides, so a short flick is enough.
        if self.pull(self.active).goal + speed * 0.22 > 0.32 {
            return self.finish(self.active, speed);
        }
        self.pull_mut(self.active).go(0.0, FALL_BACK);
        false
    }

    /// Turns the page as a key or a button does. True when it does: call [`Self::land`] after [`TURN`].
    pub fn turn(&mut self, side: Side) -> bool {
        if self.is_turning || self.is_dragging {
            return false;
        }
        self.active = side;
        self.finish(side, 0.0)
    }

    fn finish(&mut self, side: Side, speed: f64) -> bool {
        if self.is_still {
            self.index = self.neighbor(side);
            self.pull_mut(side).stand(0.0);
            return false;
        }
        self.is_turning = true;
        let pull = self.pull_mut(side);
        let left = (1.0 - pull.goal).max(0.05);
        pull.progress.velocity = speed.clamp(0.0, 12.0 * left);
        pull.go(1.0, POUR);
        true
    }

    /// The new page becomes the real one, and fresh waves slide in.
    pub fn land(&mut self) {
        self.index = self.neighbor(self.active);
        self.is_turning = false;
        for side in [Side::Leading, Side::Trailing] {
            let pull = self.pull_mut(side);
            pull.stand(HIDDEN);
            pull.go(0.0, ARRIVE);
        }
    }

    /// The side whose arrow is at `place`.
    pub fn handle_at(&self, place: Point, (width, height): (f32, f32)) -> Option<Side> {
        let other = match self.active {
            Side::Leading => Side::Trailing,
            Side::Trailing => Side::Leading,
        };
        let size = (f64::from(width), f64::from(height));
        [self.active, other].into_iter().find(|side| {
            let (center, opacity) = self.handle(*side, self.phase(*side), size);
            opacity > 0.0 && Point::distance(center, place) <= 20.0
        })
    }

    /// The middle of the arrow, inside the head of the wave, and its opacity: it fades once the wave moves.
    fn handle(&self, side: Side, phase: f64, (width, height): (f64, f64)) -> (Point, f32) {
        let pull = self.pull(side);
        let progress = pull.progress.value;
        let depth = Wave::new(progress, width, height).tip() + swell(phase, progress) - 28.0;
        let x = match side {
            Side::Leading => depth,
            Side::Trailing => width - depth,
        };
        let opacity = (1.0 - progress * 5.0).min(1.0 + progress * 2.0);
        (
            Point::new(x as f32, (pull.center_y.value * height) as f32),
            opacity.clamp(0.0, 1.0) as f32,
        )
    }

    fn phase(&self, side: Side) -> f64 {
        // Since 2001, as Apple counts: both demos breathe together.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |since| since.as_secs_f64() - 978_307_200.0);
        let clock = if self.is_still { 0.0 } else { now };
        clock * 1.7
            + match side {
                Side::Leading => 2.0,
                Side::Trailing => 0.0,
            }
    }

    /// A paint that shows the page, in the stage's points.
    fn page(&mut self, index: usize, context: &CanvasContext) -> Option<Paint> {
        let size = (context.width, context.height);
        let scale = context.scale;
        if self.pictured != (size.0, size.1, scale) {
            self.pictured = (size.0, size.1, scale);
            self.pictures = Default::default();
        }
        let picture = &mut self.pictures[index];
        if picture.is_none() {
            let pixels = |points: f32| ((points * scale).ceil() as i32).max(1);
            let info = ImageInfo::new(
                (pixels(size.0), pixels(size.1)),
                ColorType::N32,
                AlphaType::Premul,
                None,
            );
            let mut surface = context.canvas.new_surface(&info, None)?;
            surface.canvas().scale((scale, scale));
            PLACES[index].draw(surface.canvas(), index + 1, size, scale);
            *picture = Some(surface.image_snapshot());
        }
        let mut paint = solid(rgb(0.0, 0.0, 0.0));
        paint.set_shader(raw_sampler(
            picture.as_ref()?,
            FilterMode::Nearest,
            TileMode::Clamp,
            Some(&Matrix::scale((1.0 / scale, 1.0 / scale))),
        ));
        Some(paint)
    }

    fn draw_wave(&mut self, side: Side, context: &CanvasContext) {
        let (index, phase) = (self.neighbor(side), self.phase(side));
        let size = (f64::from(context.width), f64::from(context.height));
        let place = &PLACES[index];
        let canvas = context.canvas;
        // A thinner layer runs ahead of the page, as light does in the rim of a wave.
        let rim = outline(side, self.pull(side), phase - 0.7, 13.0, size);
        canvas.draw_path(&rim, &solid(opacity(place.rim, 0.55)));
        if let Some(paint) = self.page(index, context) {
            canvas.draw_path(&outline(side, self.pull(side), phase, 0.0, size), &paint);
        }
        let (center, alpha) = self.handle(side, phase, size);
        if alpha > 0.0 {
            let ring = line(solid(opacity(place.ink, 0.35 * alpha)), 1.0);
            canvas.draw_circle(center, 20.0, &ring);
            draw_chevron(context, side, center, opacity(place.ink, alpha));
        }
    }
}

fn draw_chevron(context: &CanvasContext, side: Side, center: Point, ink: Color4f) {
    let name = match side {
        Side::Leading => "chevron.left",
        Side::Trailing => "chevron.right",
    };
    let (weight, scale) = (SymbolWeight::Bold, ImageScale::Medium);
    if let Some(symbol) = symbols::drawn(name, 15.0, weight, scale, context.scale) {
        let (width, height) = (symbol.width, symbol.height);
        let place = Rect::from_xywh(
            center.x - width / 2.0,
            center.y - height / 2.0,
            width,
            height,
        );
        context.canvas.draw_image_rect_with_sampling_options(
            &symbol.image,
            None,
            place,
            FilterMode::Linear,
            &solid(ink),
        );
        return;
    }
    let back = -side.inward() as f32;
    let mut path = PathBuilder::new();
    path.move_to((center.x - 3.0 * back, center.y - 5.5))
        .line_to((center.x + 3.0 * back, center.y))
        .line_to((center.x - 3.0 * back, center.y + 5.5));
    let mut paint = line(solid(ink), 2.4);
    paint
        .set_stroke_cap(paint::Cap::Round)
        .set_stroke_join(paint::Join::Round);
    context.canvas.draw_path(&path.detach(), &paint);
}

impl Drawing for LiquidSwipeScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.leading.advance(delta.into());
        self.trailing.advance(delta.into());
        if let Some(paint) = self.page(self.index, context) {
            context.canvas.draw_paint(&paint);
        }
        let below = match self.active {
            Side::Leading => Side::Trailing,
            Side::Trailing => Side::Leading,
        };
        self.draw_wave(below, context);
        self.draw_wave(self.active, context);
    }
}

#[derive(Clone, Copy)]
enum Scenery {
    Dunes,
    Tide,
    Orchard,
    Orbit,
}

/// One page: its words, its colours and the scene it draws.
pub struct Place {
    pub title: &'static str,
    pub line: &'static str,
    scenery: Scenery,
    ink: Color4f,
    /// The colour of the layer that runs ahead of the page.
    rim: Color4f,
}

pub const PLACES: [Place; 4] = [
    Place {
        title: "Dune",
        line: "Walk until the wind has erased the way back.",
        scenery: Scenery::Dunes,
        ink: rgb(0.30, 0.05, 0.16),
        rim: rgb(1.0, 0.93, 0.74),
    },
    Place {
        title: "Tide",
        line: "Twice a day the sea returns what it borrowed.",
        scenery: Scenery::Tide,
        ink: rgb(0.93, 0.98, 1.0),
        rim: rgb(0.36, 0.86, 0.92),
    },
    Place {
        title: "Grove",
        line: "Every tree here is older than its name.",
        scenery: Scenery::Orchard,
        ink: rgb(0.05, 0.24, 0.20),
        rim: rgb(0.99, 0.97, 0.62),
    },
    Place {
        title: "Orbit",
        line: "The longest way around is also the quietest.",
        scenery: Scenery::Orbit,
        ink: rgb(1.0, 0.92, 0.97),
        rim: rgb(1.0, 0.55, 0.68),
    },
];

impl Place {
    fn draw(&self, canvas: &Canvas, number: usize, (width, height): (f32, f32), scale: f32) {
        Painter {
            canvas,
            w: width,
            h: height,
            unit: width.min(height * 1.5),
        }
        .draw(self.scenery);

        let title = (width * 0.19).min(height * 0.27);
        let margin = (width * 0.09).clamp(66.0, 92.0);
        let room = (width - 2.0 * margin).max(1.0);
        let (x, spacing) = (margin, title * 0.02);
        let mut y = height * 0.07;
        let whole = |points: f32| (points * scale).round() / scale;
        let mut write = |look: TextLook, text: &str, max_width: f32| {
            if let Some(block) = look.block(text, max_width) {
                // A view begins on a whole pixel.
                block.draw(canvas, (whole(x), whole(y)));
                y += block.height + spacing;
            }
        };
        write(
            TextLook {
                has_even_digits: true,
                ..TextLook::new((title * 0.13).max(13.0), 700, self.ink)
            },
            &format!("0{number}"),
            room,
        );
        let mut look = TextLook {
            is_expanded: true,
            tracking: -title * 0.015,
            ..TextLook::new(title, 900, self.ink)
        };
        // `.minimumScaleFactor(0.5)`.
        let natural = (look.block(self.title, f32::MAX)).map_or(0.0, |block| block.width);
        let factor = (room / natural.max(1.0)).clamp(0.5, 1.0);
        look.size *= factor;
        look.tracking *= factor;
        write(look, self.title, f32::MAX);
        write(
            TextLook::new((title * 0.16).clamp(15.0, 24.0), 500, self.ink),
            self.line,
            (title * 2.2).max(170.0).min(room),
        );
    }
}

/// Draws the scenes with SwiftUI's shapes.
struct Painter<'a> {
    canvas: &'a Canvas,
    w: f32,
    h: f32,
    unit: f32,
}

impl Painter<'_> {
    fn sky(&self, colors: &[Color4f]) {
        self.canvas
            .draw_paint(&linear(colors, (0.0, 0.0), (0.0, self.h)));
    }

    fn disc(&self, x: f32, y: f32, r: f32, colors: &[Color4f]) {
        let paint = linear(colors, (x - r * 0.6, y - r), (x + r * 0.6, y + r));
        circle(self.canvas, x, y, r, &paint);
    }

    /// Land below a line made of two waves.
    fn ground(&self, level: f32, swing: f32, turns: f32, shift: f32, colors: [Color4f; 2]) {
        let (w, h) = (self.w, self.h);
        let mut path = PathBuilder::new();
        path.move_to((0.0, h));
        for step in 0..=80 {
            let t = step as f32 / 80.0;
            let rise = (t * turns + shift).sin() + 0.35 * (t * turns * 2.3 + shift * 1.7).sin();
            path.line_to((w * t, h * (level + swing * rise)));
        }
        path.line_to((w, h));
        let paint = linear(&colors, (0.0, h * (level - swing)), (0.0, h));
        self.canvas.draw_path(&path.detach(), &paint);
    }

    /// Each dune has a lit side and a shaded side that meet on a curved ridge.
    fn dune(&self, peak: Point, foot: f32, lit: [Color4f; 2], shade: [Color4f; 2]) {
        let base = self.h * 1.02;
        let tall = base - peak.y;
        // Feet to the side of the peak and heights below it.
        let at = |across: f32, down: f32| Point::new(peak.x + foot * across, peak.y + tall * down);
        let mut left = PathBuilder::new();
        left.move_to(at(-1.0, 1.0))
            .cubic_to(at(-0.55, 0.75), at(-0.25, 0.05), peak)
            .cubic_to(at(0.3, 0.25), at(0.6, 0.85), at(1.0, 1.0));
        let mut right = PathBuilder::new();
        right
            .move_to(peak)
            .cubic_to(at(0.16, 0.35), at(-0.30, 0.6), at(-0.12, 1.0))
            .line_to(at(1.0, 1.0))
            .cubic_to(at(0.6, 0.85), at(0.3, 0.25), peak);
        for (mut path, colors) in [(left, lit), (right, shade)] {
            let paint = linear(&colors, peak, (peak.x, base));
            self.canvas.draw_path(&path.detach(), &paint);
        }
    }

    fn tree(&self, x: f32, base: f32, tall: f32, tone: [Color4f; 2]) {
        let height = self.unit * tall;
        let wide = height * 0.40;
        let foot = Point::new(self.w * x, self.h * base);
        let crown = Rect::from_xywh(foot.x - wide / 2.0, foot.y - height, wide, height * 0.80);
        let paint = linear(&tone, (crown.left, crown.top), (crown.right, crown.bottom));
        self.canvas.draw_oval(crown, &paint);
        self.canvas.save();
        let half = Rect::from_xywh(foot.x, crown.top, wide, crown.height());
        self.canvas.clip_rect(half, ClipOp::Intersect, true);
        self.canvas
            .draw_oval(crown, &solid(opacity(rgb(0.0, 0.0, 0.0), 0.13)));
        self.canvas.restore();
        let mut path = PathBuilder::new();
        path.move_to((foot.x, foot.y + 4.0))
            .line_to((foot.x, foot.y - height * 0.62));
        for (y, reach) in [(0.30, 0.26), (0.40, -0.24), (0.50, 0.17)] {
            path.move_to((foot.x, foot.y - height * y))
                .line_to((foot.x + wide * reach, foot.y - height * (y + 0.10)));
        }
        let mut paint = line(solid(rgb(0.10, 0.22, 0.20)), (height * 0.017).max(1.5));
        paint.set_stroke_cap(paint::Cap::Round);
        self.canvas.draw_path(&path.detach(), &paint);
    }

    fn draw(&self, scenery: Scenery) {
        match scenery {
            Scenery::Dunes => self.dunes(),
            Scenery::Tide => self.tide(),
            Scenery::Orchard => self.orchard(),
            Scenery::Orbit => self.orbit(),
        }
    }

    fn dunes(&self) {
        let (w, h) = (self.w, self.h);
        self.sky(&[
            rgb(1.0, 0.72, 0.36),
            rgb(1.0, 0.50, 0.38),
            rgb(0.98, 0.36, 0.42),
        ]);
        for ring in 0..3 {
            let alpha = if ring == 2 { 1.0 } else { 0.22 };
            self.disc(
                w * 0.70,
                h * 0.50,
                self.unit * (0.30 - ring as f32 * 0.05),
                &[
                    opacity(rgb(1.0, 0.95, 0.70), alpha),
                    opacity(rgb(1.0, 0.76, 0.42), alpha),
                ],
            );
        }
        let far = [rgb(0.93, 0.34, 0.40), rgb(0.80, 0.22, 0.38)];
        self.ground(0.70, 0.025, 5.0, 0.6, far);
        self.dune(
            Point::new(w * 0.88, h * 0.56),
            w * 0.52,
            [rgb(1.0, 0.66, 0.42), rgb(0.93, 0.36, 0.38)],
            [rgb(0.72, 0.18, 0.36), rgb(0.55, 0.10, 0.32)],
        );
        self.dune(
            Point::new(w * 0.42, h * 0.66),
            w * 0.60,
            [rgb(1.0, 0.80, 0.50), rgb(0.98, 0.48, 0.36)],
            [rgb(0.62, 0.13, 0.32), rgb(0.40, 0.06, 0.26)],
        );
        let near = [rgb(0.36, 0.05, 0.22), rgb(0.24, 0.03, 0.18)];
        self.ground(0.92, 0.02, 4.0, 2.2, near);
    }

    fn tide(&self) {
        let (w, h) = (self.w, self.h);
        self.sky(&[
            rgb(0.05, 0.13, 0.42),
            rgb(0.08, 0.30, 0.66),
            rgb(0.16, 0.55, 0.80),
        ]);
        let (x, y, r) = (w * 0.72, h * 0.565, self.unit * 0.16);
        let white = rgb(1.0, 1.0, 1.0);
        self.disc(x, y, r * 1.5, &[opacity(white, 0.10), opacity(white, 0.04)]);
        self.disc(x, y, r, &[rgb(1.0, 0.98, 0.90), rgb(0.80, 0.90, 1.0)]);
        let crater = [rgb(0.76, 0.85, 0.96), rgb(0.88, 0.94, 1.0)];
        self.disc(x - r * 0.3, y + r * 0.2, r * 0.18, &crater);
        let crater = [rgb(0.80, 0.87, 0.95), rgb(0.90, 0.95, 1.0)];
        self.disc(x + r * 0.35, y - r * 0.25, r * 0.12, &crater);
        let far = [rgb(0.10, 0.45, 0.74), rgb(0.04, 0.24, 0.55)];
        self.ground(0.62, 0.012, 9.0, 0.0, far);
        // The moon's path on the water, wider toward us.
        for bar in 0..9 {
            let t = bar as f32 / 8.0;
            let width = r * (0.5 + 1.7 * t) * if bar % 2 == 0 { 1.0 } else { 0.62 };
            let thick = h * (0.006 + 0.009 * t);
            let aside = if bar % 3 == 0 { r * 0.2 } else { -r * 0.1 };
            let place = Rect::from_xywh(
                x - width / 2.0 + aside,
                h * (0.655 + 0.24 * t),
                width,
                thick,
            );
            self.canvas.draw_rrect(
                RRect::new_rect_xy(place, thick / 2.0, thick / 2.0),
                &solid(opacity(rgb(1.0, 0.98, 0.88), 0.85 - 0.45 * t)),
            );
        }
        let foam = [
            opacity(rgb(0.20, 0.78, 0.86), 0.75),
            opacity(rgb(0.05, 0.36, 0.66), 0.9),
        ];
        self.ground(0.78, 0.028, 7.5, 1.1, foam);
        let middle = [rgb(0.10, 0.52, 0.76), rgb(0.03, 0.20, 0.48)];
        self.ground(0.855, 0.030, 6.0, 3.4, middle);
        let near = [rgb(0.05, 0.22, 0.52), rgb(0.02, 0.09, 0.30)];
        self.ground(0.94, 0.022, 8.0, 5.2, near);
    }

    fn orchard(&self) {
        self.sky(&[
            rgb(0.99, 0.90, 0.45),
            rgb(0.80, 0.90, 0.50),
            rgb(0.45, 0.80, 0.56),
        ]);
        let sun = [rgb(1.0, 1.0, 0.88), rgb(1.0, 0.95, 0.62)];
        self.disc(self.w * 0.58, self.h * 0.44, self.unit * 0.12, &sun);
        let far = [rgb(0.42, 0.76, 0.52), rgb(0.20, 0.56, 0.44)];
        self.ground(0.62, 0.03, 5.0, 2.5, far);
        let tree = |x, base, tall, tone| self.tree(x, base, tall, tone);
        tree(
            0.50,
            0.68,
            0.17,
            [rgb(0.30, 0.70, 0.50), rgb(0.14, 0.50, 0.42)],
        );
        tree(
            0.93,
            0.70,
            0.22,
            [rgb(0.98, 0.70, 0.36), rgb(0.88, 0.45, 0.32)],
        );
        tree(
            0.66,
            0.71,
            0.25,
            [rgb(0.22, 0.64, 0.48), rgb(0.08, 0.42, 0.38)],
        );
        let middle = [rgb(0.18, 0.58, 0.44), rgb(0.07, 0.36, 0.34)];
        self.ground(0.74, 0.03, 4.5, 0.4, middle);
        tree(
            0.80,
            0.84,
            0.42,
            [rgb(0.13, 0.55, 0.45), rgb(0.03, 0.30, 0.31)],
        );
        tree(
            0.30,
            0.83,
            0.20,
            [rgb(1.0, 0.58, 0.44), rgb(0.90, 0.32, 0.36)],
        );
        tree(
            0.45,
            0.87,
            0.30,
            [rgb(0.99, 0.80, 0.38), rgb(0.94, 0.52, 0.30)],
        );
        let near = [rgb(0.04, 0.30, 0.29), rgb(0.02, 0.17, 0.20)];
        self.ground(0.88, 0.025, 5.5, 3.9, near);
    }

    fn orbit(&self) {
        let (w, h) = (self.w, self.h);
        let white = rgb(1.0, 1.0, 1.0);
        self.sky(&[
            rgb(0.13, 0.04, 0.32),
            rgb(0.36, 0.08, 0.52),
            rgb(0.80, 0.18, 0.52),
        ]);
        for star in 0..70 {
            // Two steps that never repeat spread the stars evenly.
            let along = |step: f64| (f64::from(star) * step).fract() as f32;
            let r = if star % 6 == 0 { 1.8 } else { 0.9 };
            let (x, y) = (w * along(0.618034), h * along(0.754878));
            circle(self.canvas, x, y, r, &solid(opacity(white, 0.75)));
        }
        let (x, y, r) = (w * 0.64, h * 0.62, self.unit * 0.21);
        let tilted = |clip: Rect, draw: &dyn Fn()| {
            self.canvas.save();
            self.canvas.translate((x, y)).rotate(-18.0, None);
            self.canvas.clip_rect(clip, ClipOp::Intersect, true);
            draw();
            self.canvas.restore();
        };
        let rings = |is_front: bool| {
            let top = if is_front { 0.0 } else { -r * 2.0 };
            tilted(Rect::from_xywh(-r * 4.0, top, r * 8.0, r * 2.0), &|| {
                for (scale, width, color) in [
                    (1.45, r * 0.12, rgb(1.0, 0.80, 0.55)),
                    (1.72, r * 0.07, rgb(1.0, 0.55, 0.60)),
                    (2.35, 1.0, opacity(white, 0.4)),
                ] {
                    let (wide, high) = (r * scale, r * scale * 0.27);
                    let oval = Rect::new(-wide, -high, wide, high);
                    self.canvas.draw_oval(oval, &line(solid(color), width));
                }
            });
        };
        rings(false);
        let planet = [
            rgb(1.0, 0.72, 0.50),
            rgb(0.95, 0.30, 0.52),
            rgb(0.40, 0.10, 0.52),
        ];
        self.disc(x, y, r, &planet);
        self.canvas.save();
        let globe = Rect::new(x - r, y - r, x + r, y + r);
        self.canvas
            .clip_rrect(RRect::new_oval(globe), ClipOp::Intersect, true);
        tilted(Rect::new(-r * 2.0, -r * 2.0, r * 2.0, r * 2.0), &|| {
            for (top, thick) in [
                (-0.62, 0.10),
                (-0.36, 0.16),
                (0.02, 0.07),
                (0.30, 0.20),
                (0.68, 0.08),
            ] {
                let stripe = Rect::from_xywh(-r * 1.2, r * top, r * 2.4, r * thick);
                self.canvas.draw_oval(stripe, &solid(opacity(white, 0.13)));
            }
        });
        self.canvas.restore();
        rings(true);
        let moon = [rgb(0.70, 0.92, 1.0), rgb(0.25, 0.40, 0.85)];
        self.disc(x + r * 1.75, y - r * 1.15, r * 0.20, &moon);
        let moon = [rgb(1.0, 0.90, 0.65), rgb(0.95, 0.50, 0.42)];
        self.disc(x - r * 2.05, y + r * 0.98, r * 0.11, &moon);
    }
}

#[cfg(test)]
mod tests {
    use super::super::picture::{picture, write_png};
    use super::*;

    const SIZE: (f32, f32) = (770.0, 668.0);

    fn run(scene: &mut LiquidSwipeScene, seconds: f64) {
        for _ in 0..(seconds * 60.0) as i32 {
            scene.leading.advance(1.0 / 60.0);
            scene.trailing.advance(1.0 / 60.0);
        }
    }

    #[test]
    fn the_drop_stays_under_the_pointer() {
        for distance in [1.0, 80.0, 300.0] {
            let progress = Wave::progress_reaching(distance, 770.0);
            let tip = Wave::new(progress, 770.0, 1.0).tip();
            assert!((tip - REST_LEDGE - REST_REACH - distance).abs() < 0.1);
        }
        assert_eq!(Wave::progress_reaching(-600.0, 770.0), -0.4);
        assert!(Wave::new(1.0, 770.0, 668.0).ledge > 770.0);
    }

    #[test]
    fn a_long_drag_turns_the_page_and_a_short_one_falls_back() {
        let mut scene = LiquidSwipeScene::new();
        let start = Point::new(760.0, 300.0);
        scene.drag(start, Point::new(740.0, 300.0), SIZE);
        assert!(!scene.release(0.0, SIZE.0));
        run(&mut scene, 4.0);
        assert!(scene.trailing.progress.value.abs() < 1e-3);

        scene.drag(start, Point::new(300.0, 300.0), SIZE);
        assert!(scene.release(0.0, SIZE.0) && !scene.turn(Side::Leading));
        run(&mut scene, TURN);
        assert!(scene.trailing.progress.value > 0.98);
        scene.land();
        assert_eq!((scene.index, scene.trailing.progress.value), (1, HIDDEN));

        // A flick to the right from the middle goes back.
        let middle = Point::new(400.0, 300.0);
        scene.drag(middle, Point::new(420.0, 300.0), SIZE);
        assert!(scene.release(2500.0, SIZE.0));
        scene.land();
        assert_eq!(scene.index, 0);
    }

    #[test]
    fn every_page_is_drawn() {
        std::fs::create_dir_all("build/shots").unwrap();
        for (index, place) in PLACES.iter().enumerate() {
            let image = picture((770.0, 668.0), 1.0, |canvas| {
                place.draw(canvas, index + 1, SIZE, 1.0);
            });
            write_png(&image.unwrap(), &format!("build/shots/place-{index}.png"));
        }
    }

    #[test]
    fn with_reduce_motion_the_page_changes_at_once() {
        let mut scene = LiquidSwipeScene::new();
        scene.is_still = true;
        assert!(!scene.turn(Side::Leading));
        assert_eq!((scene.index, scene.is_turning), (3, false));
    }

    #[test]
    fn an_arrow_is_pressed_inside_its_circle() {
        let mut scene = LiquidSwipeScene::new();
        scene.is_still = true;
        let (center, opacity) = scene.handle(Side::Leading, 2.0, (770.0, 668.0));
        assert_eq!((opacity, center.y), (1.0, 480.96));
        assert_eq!(scene.handle_at(center, SIZE), Some(Side::Leading));
        assert_eq!(scene.handle_at(center + Point::new(21.0, 0.0), SIZE), None);
    }
}

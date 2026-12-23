//! A page set anew for every frame: text shaped once, lines fitted around lamps that drift.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::ops::Range;
use std::time::Instant;

use bk::canvas::{CanvasContext, Drawing, FontDesign, SystemFont};
use skia_safe::gradient::{Colors, Gradient, Interpolation, interpolation::InPremul, shaders};
use skia_safe::{
    Canvas as SkCanvas, ClipOp, Color4f, GlyphId, Paint, Point, Rect, TileMode, Vector,
};

use crate::color_mix::mix;

/// Where a word of the story may break.
pub const HYPHEN_PLACE: char = '·';

struct Break {
    /// The line shows the glyphs before `end`; the next one starts at `next`.
    end: usize,
    next: usize,
    hyphen: bool,
    paragraph: usize,
}

struct Line {
    glyphs: Range<usize>,
    hyphen: bool,
    width: f32,
    ends_paragraph: bool,
}

#[derive(Default)]
struct Cursor {
    glyph: usize,
    first_break: usize,
    starts_paragraph: bool,
}

/// Text turned into glyphs and measured. Fitting a line afterwards is arithmetic.
/// shortcut: one font without fallback and left to right only, shape each line for other scripts.
struct ShapedText {
    font: SystemFont,
    glyphs: Vec<GlyphId>,
    /// Where each glyph starts, on one endless line; one more than there are glyphs.
    x: Vec<f32>,
    is_space: Vec<bool>,
    breaks: Vec<Break>,
    last_breaks: Vec<usize>,
    hyphen: GlyphId,
    hyphen_width: f32,
}

impl ShapedText {
    fn new(paragraphs: &[&str], font: SystemFont) -> Self {
        let hyphen = font.resolve("-", f32::INFINITY);
        let mut text = Self {
            hyphen: hyphen.glyphs().next().map_or(0, |glyph| glyph.id),
            hyphen_width: hyphen.width,
            font,
            glyphs: Vec::new(),
            x: vec![0.0],
            is_space: Vec::new(),
            breaks: Vec::new(),
            last_breaks: Vec::new(),
        };
        for (number, paragraph) in paragraphs.iter().enumerate() {
            text.add(paragraph, number);
        }
        text
    }

    fn add(&mut self, source: &str, paragraph: usize) {
        let plain = source.replace(HYPHEN_PLACE, "");
        let line = self.font.resolve(&plain, f32::INFINITY);
        let first = self.glyphs.len();
        let start = self.x[first];
        // The glyph of every byte; one inside a letter or a ligature has none.
        let mut glyph_at = vec![None; plain.len() + 1];
        for (index, glyph) in line.glyphs().enumerate() {
            if index > 0 {
                self.x.push(start + glyph.at.x);
            }
            glyph_at[glyph.byte] = Some(first + index);
            self.is_space.push(plain.as_bytes()[glyph.byte] == b' ');
            self.glyphs.push(glyph.id);
        }
        self.x.push(start + line.width);

        let mut byte = 0;
        for character in source.chars() {
            let hyphen = character == HYPHEN_PLACE;
            if let Some(end) = glyph_at[byte].filter(|_| hyphen || character == ' ') {
                self.breaks.push(Break {
                    end,
                    next: if hyphen { end } else { end + 1 },
                    hyphen,
                    paragraph,
                });
            }
            if !hyphen {
                byte += character.len_utf8();
            }
        }
        self.last_breaks.push(self.breaks.len());
        self.breaks.push(Break {
            end: self.glyphs.len(),
            next: self.glyphs.len(),
            hyphen: false,
            paragraph,
        });
    }

    /// The widest word.
    fn widest(&self) -> f32 {
        let mut start = 0;
        let mut widest = 0.0f32;
        for word in self.breaks.iter().filter(|item| !item.hyphen) {
            widest = widest.max(self.x[word.end] - self.x[start]);
            start = word.next;
        }
        widest
    }

    /// The longest line that fits, or `None` when not even a part of a word does. The text starts again after its end.
    fn next_line(&self, cursor: &mut Cursor, width: f32) -> Option<Line> {
        let start = self.x[cursor.glyph];
        let first = cursor.first_break;
        let length = |item: &Break| {
            self.x[item.end] - start + if item.hyphen { self.hyphen_width } else { 0.0 }
        };
        let last = self.last_breaks[self.breaks[first].paragraph];
        let fitting = first
            + self.breaks[first..=last].partition_point(|item| self.x[item.end] - start <= width);
        let mut choice = (first..fitting).rfind(|&index| length(&self.breaks[index]) <= width)?;
        // A whole word is better than a hyphen if the line stays nearly full.
        if self.breaks[choice].hyphen
            && let Some(whole) = (first..=choice).rfind(|&index| !self.breaks[index].hyphen)
            && self.x[self.breaks[whole].end] - start > width * 0.86
        {
            choice = whole;
        }
        let item = &self.breaks[choice];
        let line = Line {
            glyphs: cursor.glyph..item.end,
            hyphen: item.hyphen,
            width: length(item),
            ends_paragraph: choice == last,
        };
        let is_over = choice + 1 == self.breaks.len();
        *cursor = Cursor {
            glyph: if is_over { 0 } else { item.next },
            first_break: if is_over { 0 } else { choice + 1 },
            starts_paragraph: choice == last,
        };
        Some(line)
    }
}

/// What a lamp covers.
#[derive(Clone, Copy)]
struct RoundObstacle {
    center: Point,
    radius: f32,
}

impl RoundObstacle {
    /// What the circle blocks of a line between two heights.
    fn blocks(self, top: f32, bottom: f32, air: f32) -> Option<(f32, f32)> {
        let away = (top - self.center.y).max(self.center.y - bottom).max(0.0);
        if away >= self.radius {
            return None;
        }
        let half = (self.radius * self.radius - away * away).sqrt() + air;
        Some((self.center.x - half, self.center.x + half))
    }
}

/// Cuts the blocked parts out of a line and keeps the pieces that are worth setting text in.
fn free_intervals(
    line: (f32, f32),
    mut blocked: Vec<(f32, f32)>,
    narrowest: f32,
) -> Vec<(f32, f32)> {
    blocked.sort_by(|one, other| one.0.total_cmp(&other.0));
    let mut free = Vec::new();
    let mut left = line.0;
    for (from, to) in blocked.into_iter().chain([(line.1, line.1)]) {
        let right = from.min(line.1);
        if right - left >= narrowest {
            free.push((left, right));
        }
        left = left.max(to);
    }
    free
}

/// Glyphs at their places, ready to be drawn in one call.
#[derive(Default)]
struct SetText {
    glyphs: Vec<GlyphId>,
    places: Vec<Point>,
    lines: usize,
}

/// How a region is filled.
#[derive(Clone, Copy, Default)]
struct Setting<'a> {
    leading: f32,
    circles: &'a [RoundObstacle],
    boxes: &'a [Rect],
    is_justified: bool,
    /// Stops at the end of the first paragraph.
    is_once: bool,
}

impl SetText {
    fn draw(&self, canvas: &SkCanvas, text: &ShapedText, paint: &Paint) {
        let (places, font) = (self.places.as_slice(), text.font.font());
        canvas.draw_glyphs_at(&self.glyphs, places, (0.0, 0.0), &font, paint);
    }

    /// `room` is the width to fill, if the line is justified.
    fn add(&mut self, line: &Line, text: &ShapedText, at: Point, room: Option<f32>, leading: f32) {
        let origin = text.x[line.glyphs.start];
        let mut extra = 0.0;
        if let Some(room) = room.filter(|_| !line.ends_paragraph) {
            let spaces = text.is_space[line.glyphs.clone()].iter();
            let spaces = spaces.filter(|is_space| **is_space).count();
            let share = (room - line.width) / spaces.max(1) as f32;
            // Beyond this, holes between the words look worse than a ragged edge.
            if spaces > 0 && share < leading * 0.42 {
                extra = share;
            }
        }
        let mut added = 0.0;
        for index in line.glyphs.clone() {
            self.glyphs.push(text.glyphs[index]);
            self.places
                .push(at + Point::new(text.x[index] - origin + added, 0.0));
            if text.is_space[index] {
                added += extra;
            }
        }
        if line.hyphen {
            self.glyphs.push(text.hyphen);
            self.places
                .push(at + Point::new(line.width - text.hyphen_width + added, 0.0));
        }
        self.lines += 1;
    }

    /// Fills a column from the top and leaves the cursor where the next column goes on.
    fn fill(&mut self, region: Rect, text: &ShapedText, cursor: &mut Cursor, setting: Setting) {
        let leading = setting.leading;
        let indent = if setting.is_justified {
            leading * 0.8
        } else {
            0.0
        };
        let mut top = region.top;
        while top + leading <= region.bottom + 0.5 {
            let bottom = top + leading;
            let circles = (setting.circles.iter())
                .filter_map(|circle| circle.blocks(top + 3.0, bottom - 3.0, 12.0));
            let boxes = (setting.boxes.iter())
                .filter(|block| block.top < bottom - 2.0 && block.bottom > top + 2.0)
                .map(|block| (block.left, block.right));
            let blocked = circles.chain(boxes).collect();
            for (left, right) in free_intervals((region.left, region.right), blocked, leading * 3.1)
            {
                let inset = if cursor.starts_paragraph { indent } else { 0.0 };
                let room = right - left - inset;
                let Some(line) = text.next_line(cursor, room) else {
                    continue;
                };
                self.add(
                    &line,
                    text,
                    Point::new(left + inset, top + leading * 0.76),
                    setting.is_justified.then_some(room),
                    leading,
                );
                if setting.is_once && line.ends_paragraph {
                    return;
                }
            }
            top = bottom;
        }
    }
}

/// The places on a page of one size.
#[derive(Default)]
struct PageFrame {
    body: Rect,
    columns: Vec<Rect>,
    gutters: Vec<f32>,
    quote: Rect,
    drop_cap: Rect,
}

const LEADING: f32 = 22.0;
const LARGEST_HEADLINE: usize = 132;
const SMALLEST_HEADLINE: usize = 22;

fn serif(size: f32, weight: f32) -> SystemFont {
    SystemFont::new(size)
        .design(FontDesign::Serif)
        .axis(b"wght", weight)
}

/// Keeps the shaped text of the page and sets it again for every frame.
struct Typesetter {
    text: ShapedText,
    cap: ShapedText,
    pull_quote: ShapedText,
    /// The headline in the sizes tried so far, the largest first.
    headlines: Vec<ShapedText>,
    /// Which of them the page uses.
    chosen: usize,
    headline: SetText,
    drop_cap: SetText,
    quote: SetText,
    body: SetText,
    size: (f32, f32),
    frame: PageFrame,
    milliseconds: f64,
}

impl Typesetter {
    fn new() -> Self {
        let first = PARAGRAPHS[0].get(..1).unwrap_or_default();
        let italic = SystemFont::new(22.0).design(FontDesign::Serif).italic();
        Self {
            text: ShapedText::new(&PARAGRAPHS, serif(15.5, 400.0)),
            cap: ShapedText::new(&[first], serif(LEADING * 3.0 / 0.74, 674.0)),
            pull_quote: ShapedText::new(&[QUOTE], italic),
            headlines: Vec::new(),
            chosen: 0,
            headline: SetText::default(),
            drop_cap: SetText::default(),
            quote: SetText::default(),
            body: SetText::default(),
            size: (0.0, 0.0),
            frame: PageFrame::default(),
            milliseconds: 0.0,
        }
    }

    fn column_count(width: f32) -> usize {
        match width {
            ..620.0 => 1,
            ..980.0 => 2,
            ..1500.0 => 3,
            _ => 4,
        }
    }

    /// Sets the headline at the largest size at which no word is cut and it takes at most a quarter of the page.
    /// Returns its height.
    fn set_headline(&mut self, page: Rect) -> f32 {
        for (index, size) in (SMALLEST_HEADLINE..=LARGEST_HEADLINE)
            .rev()
            .step_by(2)
            .enumerate()
        {
            let points = size as f32;
            if index == self.headlines.len() {
                (self.headlines).push(ShapedText::new(&[HEADLINE], serif(points, 810.0)));
            }
            let shaped = &self.headlines[index];
            let is_last = size == SMALLEST_HEADLINE;
            if shaped.widest() > page.width() && !is_last {
                continue;
            }
            let mut attempt = SetText::default();
            let left = page.left - points * 0.04;
            attempt.fill(
                Rect::from_xywh(left, page.top, page.width(), 2000.0),
                shaped,
                &mut Cursor::default(),
                Setting {
                    leading: points * 0.98,
                    is_once: true,
                    ..Setting::default()
                },
            );
            let height = attempt.lines as f32 * points * 0.98;
            if height <= page.height() * 0.27 || is_last {
                (self.headline, self.chosen) = (attempt, index);
                return height;
            }
        }
        0.0
    }

    /// Everything that depends only on the size of the page.
    fn set_frame(&mut self, size: (f32, f32)) {
        if size == self.size {
            return;
        }
        self.size = size;
        let count = Self::column_count(size.0);
        let margin = if count == 1 { 20.0 } else { 40.0 };
        let gap = 32.0;
        let page = Rect::from_xywh(
            margin,
            18.0,
            (size.0 - margin * 2.0).max(80.0),
            (size.1 - 26.0).max(80.0),
        );
        let top = page.top + self.set_headline(page) + 24.0;
        let body = Rect::from_xywh(page.left, top, page.width(), (page.bottom - top).max(0.0));
        let width = (page.width() - gap * (count - 1) as f32) / count as f32;
        let columns: Vec<Rect> = (0..count)
            .map(|index| {
                let left = page.left + index as f32 * (width + gap);
                Rect::from_xywh(left, top, width, body.height())
            })
            .collect();
        let gutters: Vec<f32> = (columns.iter().skip(1))
            .map(|column| column.left - gap / 2.0)
            .collect();

        self.drop_cap = SetText::default();
        let mut drop_cap = Rect::default();
        if let Some(line) = (self.cap).next_line(&mut Cursor::default(), f32::INFINITY) {
            let at = Point::new(page.left - 3.0, top + LEADING * 2.76);
            self.drop_cap.add(&line, &self.cap, at, None, 0.0);
            drop_cap = Rect::from_xywh(page.left, top, line.width + 6.0, LEADING * 3.0);
        }

        self.quote = SetText::default();
        let mut quote = Rect::default();
        if body.height() > if count == 1 { 380.0 } else { 250.0 } {
            // The quote stands across the last gutter, or fills the only column.
            let quote_width = match count {
                1 => width,
                _ => (width * 0.95).min(330.0),
            };
            let center = gutters.last().copied().unwrap_or(page.center_x());
            let left = center - quote_width / 2.0;
            let from = top + (body.height() * 0.4 / LEADING).round() * LEADING;
            self.quote.fill(
                Rect::from_xywh(left + 18.0, from + 12.0, quote_width - 36.0, 400.0),
                &self.pull_quote,
                &mut Cursor::default(),
                Setting {
                    leading: 28.0,
                    is_once: true,
                    ..Setting::default()
                },
            );
            let height = self.quote.lines as f32 * 28.0 + 24.0;
            quote = Rect::from_xywh(left, from, quote_width, height);
        }
        self.frame = PageFrame {
            body,
            columns,
            gutters,
            quote,
            drop_cap,
        };
    }

    fn set_text(&mut self, circles: &[RoundObstacle]) {
        let start = Instant::now();
        let mut page = SetText::default();
        page.glyphs.reserve(self.body.glyphs.len() + 200);
        page.places.reserve(self.body.places.len() + 200);
        // The drop cap already shows the first letter.
        let mut cursor = Cursor {
            glyph: 1,
            ..Cursor::default()
        };
        let beside = if self.frame.columns.len() == 1 {
            0.0
        } else {
            14.0
        };
        let quote = self.frame.quote.with_outset((beside, 7.0));
        for column in &self.frame.columns {
            page.fill(
                *column,
                &self.text,
                &mut cursor,
                Setting {
                    leading: LEADING,
                    circles,
                    boxes: &[quote, self.frame.drop_cap],
                    is_justified: true,
                    is_once: false,
                },
            );
        }
        self.body = page;
        let took = start.elapsed().as_secs_f64() * 1000.0;
        self.milliseconds = match self.milliseconds {
            0.0 => took,
            before => before * 0.95 + took * 0.05,
        };
    }
}

struct Lamp {
    at: Point,
    speed: Vector,
    /// Share of the page's smaller side.
    share: f32,
    radius: f32,
    color: Color4f,
}

/// Round lights that drift over a page, push each other away and can be thrown.
pub struct Lamps {
    all: [Lamp; 4],
    /// Empty until the first step.
    area: Rect,
}

/// A new number from 0 to 1.
fn random() -> f32 {
    (RandomState::new().build_hasher().finish() >> 40) as f32 / (1 << 24) as f32
}

impl Lamps {
    fn new() -> Self {
        // Positions are shares of the page until the first step knows its size.
        let lamp = |x, y, share, speed: (f32, f32), [r, g, b]: [f32; 3]| Lamp {
            at: Point::new(x, y),
            speed: speed.into(),
            share,
            radius: 0.0,
            color: Color4f::new(r, g, b, 1.0),
        };
        Self {
            all: [
                lamp(0.4, 0.24, 0.15, (17.0, 9.0), [1.0, 0.62, 0.2]),
                lamp(0.86, 0.2, 0.1, (-12.0, 13.0), [0.35, 0.55, 1.0]),
                lamp(0.2, 0.78, 0.12, (13.0, -12.0), [1.0, 0.32, 0.45]),
                lamp(0.8, 0.86, 0.09, (-15.0, -8.0), [0.2, 0.78, 0.66]),
            ],
            area: Rect::default(),
        }
    }

    /// A narrow page has room for two.
    fn count(&self) -> usize {
        if self.area.width() < 580.0 { 2 } else { 4 }
    }

    fn shown(&self) -> &[Lamp] {
        &self.all[..self.count()]
    }

    fn circles(&self) -> Vec<RoundObstacle> {
        (self.shown().iter())
            .map(|lamp| RoundObstacle {
                center: lamp.at,
                radius: lamp.radius,
            })
            .collect()
    }

    pub fn index_at(&self, point: Point) -> Option<usize> {
        (self.shown().iter()).rposition(|lamp| (lamp.at - point).length() <= lamp.radius)
    }

    pub fn drag(&mut self, index: usize, to: Point) {
        self.all[index].at = to;
        self.contain(index);
    }

    pub fn release(&mut self, index: usize, velocity: Vector) {
        self.all[index].speed = Vector::new(
            velocity.x.clamp(-900.0, 900.0),
            velocity.y.clamp(-900.0, 900.0),
        );
    }

    pub fn nudge(&mut self, by: Vector) {
        self.drag(0, self.all[0].at + by);
    }

    pub fn scatter(&mut self) {
        if self.area.is_empty() {
            return;
        }
        let area = self.area;
        for index in 0..self.all.len() {
            self.all[index].at = Point::new(
                area.left + area.width() * random(),
                area.top + area.height() * random(),
            );
            self.contain(index);
        }
        // Without motion nothing else would push apart lamps that landed on each other.
        for _ in 0..40 {
            self.separate(None, 0.5);
        }
        for index in 0..self.all.len() {
            self.contain(index);
        }
    }

    /// Lamps keep their relative places when the window changes.
    fn set_area(&mut self, area: Rect) {
        if area == self.area || area.is_empty() {
            return;
        }
        let old = match self.area.is_empty() {
            true => Rect::from_wh(1.0, 1.0),
            false => self.area,
        };
        self.area = area;
        for index in 0..self.all.len() {
            let lamp = &mut self.all[index];
            lamp.at = Point::new(
                area.left + (lamp.at.x - old.left) / old.width() * area.width(),
                area.top + (lamp.at.y - old.top) / old.height() * area.height(),
            );
            let side = area.width().min(area.height());
            lamp.radius = (side * lamp.share * 1.15).clamp(26.0, 120.0);
            self.contain(index);
        }
    }

    /// Drifts on, except for the lamp that is held.
    fn step(&mut self, delta: f32, quote: Rect, held: Option<usize>) {
        for index in (0..self.count()).filter(|index| Some(*index) != held) {
            let lamp = &mut self.all[index];
            // A thrown lamp slows down until it drifts again.
            let speed = lamp.speed.length().max(1.0);
            lamp.speed *= 1.0 + (18.0 - speed) / speed * (1.6 * delta).min(1.0);
            lamp.at += lamp.speed * delta;
            // The quote is no place for a lamp: push it out along the shortest way.
            if !quote.is_empty() {
                let nearest = Point::new(
                    lamp.at.x.clamp(quote.left, quote.right),
                    lamp.at.y.clamp(quote.top, quote.bottom),
                );
                let away = lamp.at - nearest;
                let distance = away.length();
                if distance < lamp.radius + 10.0 {
                    let out = match distance > 0.1 {
                        true => away * (1.0 / distance),
                        false => Vector::new(0.0, -1.0),
                    };
                    lamp.speed += out * (90.0 * delta);
                    lamp.at += out * (20.0 * delta);
                }
            }
            self.contain(index);
        }
        self.separate(held, (3.0 * delta).min(1.0));
    }

    fn separate(&mut self, held: Option<usize>, share: f32) {
        for a in 0..self.count() {
            for b in a + 1..self.count() {
                let between = self.all[b].at - self.all[a].at;
                let distance = between.length().max(0.1);
                let overlap = self.all[a].radius + self.all[b].radius + 16.0 - distance;
                if overlap <= 0.0 {
                    continue;
                }
                for (index, sign) in [(a, -0.5), (b, 0.5)] {
                    if Some(index) != held {
                        self.all[index].at += between * (overlap * share * sign / distance);
                    }
                }
            }
        }
    }

    fn contain(&mut self, index: usize) {
        let (area, lamp) = (self.area, &mut self.all[index]);
        if area.is_empty() {
            return;
        }
        // Up to a third of a lamp may leave the text, which looks less like a box of balls.
        let field = area.with_inset((
            (lamp.radius * 0.7).min(area.width() / 2.0),
            (lamp.radius * 0.7).min(area.height() / 2.0),
        ));
        if lamp.at.x < field.left {
            (lamp.at.x, lamp.speed.x) = (field.left, lamp.speed.x.abs());
        }
        if lamp.at.x > field.right {
            (lamp.at.x, lamp.speed.x) = (field.right, -lamp.speed.x.abs());
        }
        if lamp.at.y < field.top {
            (lamp.at.y, lamp.speed.y) = (field.top, lamp.speed.y.abs());
        }
        if lamp.at.y > field.bottom {
            (lamp.at.y, lamp.speed.y) = (field.bottom, -lamp.speed.y.abs());
        }
    }
}

/// The colour of the page, also behind the controls.
pub fn paper(is_dark: bool) -> [f32; 3] {
    match is_dark {
        true => [0.045, 0.05, 0.095],
        false => [0.965, 0.94, 0.89],
    }
}

pub struct TextFlowScene {
    setter: Typesetter,
    pub lamps: Lamps,
    pub is_dark: bool,
    /// The lamps stay where they are.
    pub is_still: bool,
    /// The lamp in the user's hand.
    pub held: Option<usize>,
}

impl TextFlowScene {
    pub fn new() -> Self {
        Self {
            setter: Typesetter::new(),
            lamps: Lamps::new(),
            is_dark: false,
            is_still: false,
            held: None,
        }
    }

    /// What it took to set the last frame.
    pub fn effort(&self) -> String {
        format!(
            "{} lines in {:.2} ms",
            self.setter.body.lines, self.setter.milliseconds
        )
    }

    fn draw_rules(&self, canvas: &SkCanvas, ink: Color4f) {
        let frame = &self.setter.frame;
        let paint = fill(Color4f { a: 0.35, ..ink });
        canvas.save();
        // Column rules stop at the quote, which stands across them.
        if !frame.quote.is_empty() {
            let quote = frame.quote.with_outset((0.0, 8.0));
            canvas.clip_rect(quote, ClipOp::Difference, true);
        }
        let body = frame.body;
        for x in &frame.gutters {
            let rule = Rect::from_xywh(*x, body.top + 4.0, 0.5, body.height() - 8.0);
            canvas.draw_rect(rule, &paint);
        }
        let line = Rect::from_xywh(body.left, body.top - 13.0, body.width(), 1.0);
        canvas.draw_rect(line, &paint);
        canvas.restore();
    }

    fn draw_lamp(&self, canvas: &SkCanvas, lamp: &Lamp) {
        let is_dark = self.is_dark;
        let radius = lamp.radius;
        let glow = radius * 2.3;
        let shine = |a: f32| Color4f { a, ..lamp.color };
        let [near, far] = if is_dark { [0.5, 0.14] } else { [0.42, 0.1] };
        // The glow starts at the rim of a smaller circle.
        let rim = radius * 0.6 / glow;
        draw_glow(
            canvas,
            (lamp.at, glow),
            (lamp.at, glow),
            &[shine(near), shine(far), shine(0.0)],
            &[rim, rim + (1.0 - rim) / 2.0, 1.0],
        );
        // Hot in the middle and coloured at the rim, like a street lamp in mist.
        let white = |share| mix(lamp.color, Color4f::new(1.0, 1.0, 1.0, 1.0), share);
        let [middle, half] = if is_dark { [0.92, 0.6] } else { [0.8, 0.45] };
        draw_glow(
            canvas,
            (lamp.at, radius),
            (
                lamp.at - Point::new(radius * 0.12, radius * 0.16),
                radius * 1.12,
            ),
            &[white(middle), white(half), lamp.color, white(0.2)],
            &[0.0, 0.4, 0.92, 1.0],
        );
    }
}

fn fill(color: Color4f) -> Paint {
    let mut paint = Paint::new(color, None);
    paint.set_anti_alias(true);
    paint
}

/// A circle filled with a gradient that runs out from the middle of another one.
fn draw_glow(
    canvas: &SkCanvas,
    circle: (Point, f32),
    gradient: (Point, f32),
    colors: &[Color4f],
    stops: &[f32],
) {
    let colors = Colors::new(colors, Some(stops), TileMode::Clamp, None);
    let interpolation = Interpolation {
        in_premul: InPremul::Yes,
        ..Interpolation::default()
    };
    let shader = shaders::radial_gradient(gradient, &Gradient::new(colors, interpolation), None);
    let mut paint = fill(Color4f::new(0.0, 0.0, 0.0, 1.0));
    paint.set_shader(shader).set_dither(true);
    canvas.draw_circle(circle.0, circle.1, &paint);
}

impl Drawing for TextFlowScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.setter.set_frame((context.width, context.height));
        self.lamps.set_area(self.setter.frame.body);
        if !self.is_still && !self.lamps.area.is_empty() {
            self.lamps.step(delta, self.setter.frame.quote, self.held);
        }
        self.setter.set_text(&self.lamps.circles());

        let color = |[r, g, b]: [f32; 3]| Color4f::new(r, g, b, 1.0);
        let (ink, accent) = match self.is_dark {
            true => (color([0.92, 0.89, 0.83]), color([1.0, 0.72, 0.38])),
            false => (color([0.13, 0.1, 0.1]), color([0.78, 0.25, 0.1])),
        };
        let canvas = context.canvas;
        self.draw_rules(canvas, ink);
        for lamp in self.lamps.shown() {
            self.draw_lamp(canvas, lamp);
        }
        let setter = &self.setter;
        let (ink, accent) = (fill(ink), fill(accent));
        let quote = setter.frame.quote;
        if !quote.is_empty() {
            for y in [quote.top, quote.bottom] {
                let rule = Rect::from_xywh(quote.left + 16.0, y - 1.0, quote.width() - 32.0, 2.0);
                canvas.draw_rect(rule, &accent);
            }
        }
        if let Some(shaped) = setter.headlines.get(setter.chosen) {
            setter.headline.draw(canvas, shaped, &ink);
        }
        setter.body.draw(canvas, &setter.text, &ink);
        setter.drop_cap.draw(canvas, &setter.cap, &accent);
        setter.quote.draw(canvas, &setter.pull_quote, &accent);
    }
}

pub const HEADLINE: &str = "The City Keeps Its Own Moons";
pub const QUOTE: &str =
    "Nobody decided what colour the night should be. It was added up, one lamp at a time.";
/// A dot marks where a word may break.
pub const PARAGRAPHS: [&str; 7] = [
    "At a quar·ter past five in win·ter the lamps on the har·bour road come on, not together but in a slow run, as if some·one were walk·ing along the quay and touch·ing each one. For a minute they are pink and do no good at all. Then they warm up, the pink turns to amber, and the wet stones below them begin to look like some·thing you could spend.",
    "Peo·ple who grow up inland are told that night is dark. Peo·ple who grow up here know that it is orange, with a green edge where the phar·macy stays open and a thin blue seam under every door behind which some·body is not asleep. The dark is still there, of course. It has only moved. It lives between the lamps now, in pieces, and it has learned to be quick.",
    "Light does not really fall on a city. It leaks out of it. It comes through cur·tains that were bought too short, through the slats of a fish shop at four in the morn·ing, through the glass bricks of a stair·well where the switch has a timer and the timer is always wrong. Add it all together and you can see the town from forty miles out at sea, a low glow with no cen·tre, like bread under a cloth.",
    "The pilots who bring the ships in do not care for the glow. They read the small lights. A red one that blinks twice is a rock. A white one that never blinks is the wall that was built because of the rock. Between them lies a road that nobody can see, eleven metres deep, and every cap·tain who has used it will tell you that it bends to the left, although on the chart it is straight.",
    "Water is the rea·son that any of this is worth look·ing at. A dry street takes the light and keeps it. A wet one hands it back, longer than before and with the edges combed out. After rain there are two cities, and the lower one is bet·ter. It has no lit·ter and no signs. Its tow·ers trem·ble when a bus goes by and then put them·selves together again, patient·ly, from the bot·tom up.",
    "There was a plan once to change every lamp for a bet·ter one. The new light was white and even and cost half as much. It showed the colour of cars and the faces of strangers, and it was tried on three streets by the sta·tion. For the first time the peo·ple there saw how their houses looked at night. By spring they had sent a let·ter with four hun·dred names, and the let·ter asked for the old mis·take back.",
    "So the amber stayed, along the water at least. The moon still rises behind the grain silos and does its best, but it has a lot of com·pa·ny. Chil·dren point at it and at the lamps with the same fin·ger. From the bridge you can watch them all at once, the ones that drift and the ones that stand, and the dark mak·ing room for each of them, and clos·ing again behind it like a sen·tence that knows where it is going.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_keep_both_sides_of_an_obstacle() {
        let line = (0.0, 300.0);
        assert_eq!(
            free_intervals(line, vec![(100.0, 180.0)], 40.0),
            [(0.0, 100.0), (180.0, 300.0)]
        );
        assert!(free_intervals(line, vec![(150.0, 280.0), (20.0, 160.0)], 40.0).is_empty());
        assert_eq!(
            free_intervals(line, vec![(-50.0, 30.0), (290.0, 400.0)], 40.0),
            [(30.0, 290.0)]
        );
        let circle = RoundObstacle {
            center: Point::new(100.0, 100.0),
            radius: 50.0,
        };
        assert_eq!(circle.blocks(90.0, 110.0, 0.0), Some((50.0, 150.0)));
        assert_eq!(circle.blocks(130.0, 150.0, 10.0), Some((50.0, 150.0)));
        assert_eq!(circle.blocks(151.0, 170.0, 0.0), None);
    }

    #[test]
    fn lines_fit_and_lose_no_glyph() {
        let text = ShapedText::new(&PARAGRAPHS, serif(15.0, 400.0));
        let mut cursor = Cursor::default();
        let (mut expected, mut width) = (0, 60.0);
        loop {
            let start = cursor.glyph;
            assert!(start == expected || (start == expected + 1 && text.is_space[expected]));
            let line = text.next_line(&mut cursor, width).expect("a part fits");
            assert!(line.width <= width && !line.glyphs.is_empty());
            expected = line.glyphs.end;
            width = if width > 400.0 { 60.0 } else { width + 37.0 };
            if cursor.glyph == 0 {
                break;
            }
        }
        assert_eq!(expected, text.glyphs.len());
        assert_eq!(text.x.len(), text.glyphs.len() + 1);
        assert!(text.x.is_sorted() && !text.glyphs.contains(&0));
    }

    #[test]
    fn narrow_gaps_leave_the_text_alone() {
        let text = ShapedText::new(&["extraordinary"], serif(15.0, 400.0));
        let mut cursor = Cursor::default();
        assert!(text.next_line(&mut cursor, 8.0).is_none());
        assert_eq!(cursor.glyph, 0);
    }

    #[test]
    fn thrown_lamps_stay_on_the_page() {
        let mut lamps = Lamps::new();
        lamps.set_area(Rect::from_xywh(40.0, 200.0, 690.0, 400.0));
        lamps.drag(0, Point::new(2000.0, -50.0));
        assert_eq!(lamps.index_at(lamps.all[0].at), Some(0));
        lamps.release(0, Vector::new(-5000.0, 300.0));
        assert_eq!(lamps.all[0].speed.x, -900.0);
        for _ in 0..600 {
            lamps.step(1.0 / 60.0, Rect::default(), None);
        }
        for lamp in &lamps.all {
            assert!(lamp.at.x >= lamps.area.left && lamp.at.x <= lamps.area.right);
            assert!(lamp.at.y >= lamps.area.top && lamp.at.y <= lamps.area.bottom);
            assert!((10.0..30.0).contains(&lamp.speed.length()));
        }
    }
}

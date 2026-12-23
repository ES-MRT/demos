//! Drums of flaps that turn one way, what they can say, and one shader that draws them all.

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::{ShaderFunction, sampler};
use std::ffi::c_void;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::time::{SystemTime, UNIX_EPOCH};

use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{
    AlphaType, BlurStyle, ClipOp, Color, Color4f, ColorType, Data, FilterMode, Image, ImageInfo,
    MaskFilter, MipmapMode, Paint, Point, RRect, Rect, SamplingOptions, Shader, Size, TileMode,
    images, surfaces,
};

use super::flap_board_clatter::Clatter;
use crate::system_type::{Face, Glyphs};

/// The flaps of one cell in the order they hang on its drum. A drum turns only one way.
const DRUM: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:;!?'\"-/&+()#🟥🟧🟨🟩🟦🟪⬜";
const FLAPS: usize = 59;
const PAINTS: usize = 7;

/// The flap for a character; accents are dropped and unknown ones are blank.
fn place(character: char) -> usize {
    let upper = character.to_uppercase().next().unwrap_or(character);
    let plain = match upper {
        'À'..='Å' | 'Ā' | 'Ă' | 'Ą' | 'Ǎ' => 'A',
        'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => 'C',
        'Ď' => 'D',
        'È'..='Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => 'E',
        'Ĝ' | 'Ğ' | 'Ġ' | 'Ģ' => 'G',
        'Ĥ' => 'H',
        'Ì'..='Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => 'I',
        'Ĵ' => 'J',
        'Ķ' => 'K',
        'Ĺ' | 'Ļ' | 'Ľ' => 'L',
        'Ñ' | 'Ń' | 'Ņ' | 'Ň' => 'N',
        'Ò'..='Ö' | 'Ō' | 'Ŏ' | 'Ő' | 'Ơ' => 'O',
        'Ŕ' | 'Ŗ' | 'Ř' => 'R',
        'Ś' | 'Ŝ' | 'Ş' | 'Š' | 'Ș' => 'S',
        'Ţ' | 'Ť' | 'Ț' => 'T',
        'Ù'..='Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' | 'Ư' => 'U',
        'Ŵ' => 'W',
        'Ý' | 'Ŷ' | 'Ÿ' => 'Y',
        'Ź' | 'Ż' | 'Ž' => 'Z',
        other => other,
    };
    DRUM.chars().position(|flap| flap == plain).unwrap_or(0)
}

#[derive(Clone, Copy)]
struct Flap {
    /// The flap that is showing; the next one is on its way down while `phase` is above 0.
    shown: usize,
    phase: f32,
    remaining: usize,
    delay: f32,
}

impl Flap {
    fn new(shown: usize) -> Self {
        Self {
            shown,
            phase: 0.0,
            remaining: 0,
            delay: 0.0,
        }
    }

    fn next(self) -> usize {
        (self.shown + 1) % FLAPS
    }

    fn turn(&mut self, target: usize, delay: f32) {
        self.remaining = (target + FLAPS - self.shown) % FLAPS;
        // A flap that is already falling cannot go back up.
        if self.remaining == 0 && self.phase > 0.0 {
            self.remaining = FLAPS;
        }
        self.delay = delay;
    }

    /// Once around, back to the same flap.
    fn spin(&mut self) {
        if self.remaining == 0 {
            self.remaining = FLAPS;
        }
    }

    /// Moves on by `delta` seconds and returns how many flaps have landed.
    fn step(&mut self, delta: f32) -> usize {
        if self.remaining == 0 {
            return 0;
        }
        if self.delay > 0.0 {
            self.delay -= delta;
            return 0;
        }
        let mut landed = 0;
        // The drum brakes for the last flap.
        self.phase += delta * if self.remaining == 1 { 7.0 } else { 25.0 };
        while self.phase >= 1.0 && self.remaining > 0 {
            self.phase -= 1.0;
            self.shown = self.next();
            self.remaining -= 1;
            landed += 1;
        }
        if self.remaining == 0 {
            self.phase = 0.0;
        }
        landed
    }
}

/// How many cells fit, and where.
#[derive(Clone, Copy, PartialEq)]
struct FlapGrid {
    columns: usize,
    rows: usize,
    cell: Size,
    frame: Rect,
}

const GAP: Size = Size::new(3.0, 7.0);

impl FlapGrid {
    fn new(width: f32, height: f32) -> Self {
        let room = Size::new((width - 64.0).max(60.0), (height - 64.0).max(60.0));
        let mut side = 25.0;
        let (columns, rows) = loop {
            side += 1.0;
            let columns = ((room.width + GAP.width) / (side + GAP.width)) as usize;
            let rows = ((room.height + GAP.height) / (side * 1.55 + GAP.height)) as usize;
            if columns.max(1) * rows.max(1) <= 230 {
                break (columns.max(1), rows.max(1));
            }
        };
        // The cells grow into what is left over on both sides.
        let side = ((room.width + GAP.width) / columns as f32 - GAP.width)
            .min(((room.height + GAP.height) / rows as f32 - GAP.height) / 1.55);
        let cell = Size::new(side, side * 1.55);
        let used = Size::new(
            columns as f32 * (cell.width + GAP.width) - GAP.width,
            rows as f32 * (cell.height + GAP.height) - GAP.height,
        );
        Self {
            columns,
            rows,
            cell,
            frame: Rect::from_xywh(
                (width - used.width) / 2.0,
                (height - used.height) / 2.0,
                used.width,
                used.height,
            ),
        }
    }

    fn index_at(&self, point: Point) -> Option<usize> {
        let frame = self.frame;
        if point.x < frame.left
            || point.x >= frame.right
            || point.y < frame.top
            || point.y >= frame.bottom
        {
            return None;
        }
        let column = ((point.x - frame.left) / (self.cell.width + GAP.width)) as usize;
        let row = ((point.y - frame.top) / (self.cell.height + GAP.height)) as usize;
        Some(row.min(self.rows - 1) * self.columns + column.min(self.columns - 1))
    }
}

/// What the board can say. Every message is written for the grid it gets.
#[derive(Clone, Debug, PartialEq)]
enum FlapMessage {
    Departures,
    Sunset,
    Words(String),
}

/// Town, platform, colour, and the minutes until it leaves.
const TRAINS: [(&str, &str, char, u32); 10] = [
    ("Northhaven", "3", '🟦', 4),
    ("Marrow Bay", "11", '🟥', 9),
    ("Ostervale", "2", '🟩', 16),
    ("Port Alder", "7", '🟦', 21),
    ("Glasswick", "5", '🟧', 33),
    ("Tin Bridge", "9", '🟥', 38),
    ("Lower Fenn", "1", '🟩', 47),
    ("Saltmere", "12", '🟪', 52),
    ("Amberley", "4", '🟨', 64),
    ("Hollowpine", "6", '🟧', 71),
];

impl FlapMessage {
    /// What the board shows by itself, one after the other.
    fn program(place: usize) -> Self {
        match place % 4 {
            0 => Self::Departures,
            1 => Self::Words("The next train is always the one you were early for".into()),
            2 => Self::Sunset,
            _ => Self::Words(
                "Somewhere a door is closing. Another platform has just been swept".into(),
            ),
        }
    }

    fn spoken(&self) -> String {
        match self {
            Self::Departures => {
                let trains =
                    TRAINS.map(|(town, platform, ..)| format!("{town}, platform {platform}"));
                format!("Departures: {}", trains.join("; "))
            }
            Self::Sunset => "A sunset made of coloured flaps".into(),
            Self::Words(text) => text.clone(),
        }
    }

    /// One row of exactly `columns` characters for each of `rows`. `now` is in minutes since midnight.
    fn lines(&self, columns: usize, rows: usize, now: u32) -> Vec<Vec<char>> {
        let mut lines = match self {
            Self::Departures => timetable(columns, rows, now),
            Self::Sunset => sunset(columns, rows),
            Self::Words(text) => centered(text, columns, rows),
        };
        lines.resize(rows, String::new());
        (lines.iter())
            .map(|line| {
                let line = line.chars().chain(std::iter::repeat(' '));
                line.take(columns).collect()
            })
            .collect()
    }
}

/// `right` ends at the last column, and `left` gives way to it.
fn spread(left: &str, right: &str, columns: usize) -> String {
    let taken = right.chars().count();
    let room = columns.saturating_sub(if taken == 0 { 0 } else { taken + 1 });
    let left: String = left.chars().take(room).collect();
    let gap = columns.saturating_sub(left.chars().count() + taken);
    left + &" ".repeat(gap) + right
}

fn timetable(columns: usize, rows: usize, now: u32) -> Vec<String> {
    let clock = |wait: u32| {
        let minutes = now + wait;
        format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
    };
    let time = if columns >= 18 {
        clock(0)
    } else {
        String::new()
    };
    let mut lines = vec![spread("Departures", &time, columns)];
    if rows > 6 {
        lines.push(String::new());
    }
    for (town, platform, paint, wait) in TRAINS {
        let time = format!("{paint} {}", clock(wait));
        if columns >= 20 {
            let status = match wait {
                _ if columns < 30 => "",
                16 => "LATE   ",
                _ => "ON TIME",
            };
            let left = format!("{time} {town}");
            lines.push(spread(&left, &format!("{status}{platform:>3}"), columns));
        } else {
            lines.push(spread(&time, platform, columns));
            lines.push(town.into());
        }
    }
    // Half a train is no use to anybody.
    let titles = if rows > 6 { 2 } else { 1 };
    if columns < 20 && rows < lines.len() && rows.saturating_sub(titles) % 2 == 1 {
        lines.truncate(rows - 1);
    }
    lines
}

fn sunset(columns: usize, rows: usize) -> Vec<String> {
    let horizon = rows as f32 * 0.68;
    let radius = (rows.min(columns) as f32 * 0.68).max(1.0);
    let flap = |row: usize, column: usize| {
        let x = column as f32 + 0.5 - columns as f32 / 2.0;
        let y = row as f32 + 0.5;
        if y > horizon {
            // The sun's road on the water.
            let is_lit = x.abs() < columns as f32 * 0.09 + (y - horizon);
            return if is_lit && (row + column).is_multiple_of(2) {
                '🟧'
            } else {
                '🟦'
            };
        }
        // A cell is about half as wide as it is high.
        match (x * 0.62).hypot(y - horizon) / radius {
            ..0.3 => '🟨',
            ..0.5 => '🟧',
            ..0.72 => '🟥',
            ..0.95 => '🟪',
            _ if (row * 7 + column * 5).is_multiple_of(11) => '⬜',
            _ => ' ',
        }
    };
    (0..rows)
        .map(|row| (0..columns).map(|column| flap(row, column)).collect())
        .collect()
}

fn centered(text: &str, columns: usize, rows: usize) -> Vec<String> {
    let length = |line: &str| line.chars().count();
    let mut lines: Vec<String> = Vec::new();
    // Shorter lines than the board allows look better on a wide one.
    let limit = if columns > 22 {
        columns * 3 / 4
    } else {
        columns
    };
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(last) if length(last) + 1 + length(word) <= limit => {
                last.push(' ');
                last.push_str(word);
            }
            _ => {
                let word: Vec<char> = word.chars().collect();
                lines.extend(word.chunks(columns).map(|part| part.iter().collect()));
            }
        }
    }
    // Air between the lines when there is room for it.
    if lines.len() * 2 < rows {
        let last = lines.len().saturating_sub(1);
        lines = (lines.into_iter().enumerate())
            .flat_map(|(index, line)| {
                [Some(line), (index < last).then(String::new)]
                    .into_iter()
                    .flatten()
            })
            .collect();
    }
    let above = rows.saturating_sub(lines.len()) / 2;
    let lines = (lines.iter()).map(|line| " ".repeat((columns - length(line)) / 2) + line);
    std::iter::repeat_n(String::new(), above)
        .chain(lines)
        .collect()
}

/// The time of day in the user's time zone, in minutes since midnight.
fn minutes_now() -> u32 {
    /// `struct tm`: seconds, minutes, hours, and fields that are not read here.
    #[repr(C, align(8))]
    struct Parts([i32; 16]);
    unsafe extern "C" {
        fn localtime_r(time: *const i64, parts: *mut Parts) -> *mut c_void;
    }
    let seconds = (SystemTime::now().duration_since(UNIX_EPOCH))
        .map_or(0, |time| time.as_secs().cast_signed());
    let mut parts = Parts([0; 16]);
    // SAFETY: both pointers are valid for the call, and 64 bytes hold the 56 of `struct tm`.
    unsafe { localtime_r(&raw const seconds, &raw mut parts) };
    (parts.0[2] * 60 + parts.0[1]).max(0).cast_unsigned()
}

/// Pixels of a letter in the picture of all of them, eight in a row.
const LETTER: Size = Size::new(128.0, 200.0);

/// All letters of the drum in one picture, and that picture in halves, quarters and so on.
fn letters() -> Option<Vec<Image>> {
    let size = (LETTER.width as i32 * 8, LETTER.height as i32 * 8);
    let mut surface = surfaces::raster_n32_premul(size)?;
    let font = Face::Sans.font(152.0, &[(b"opsz", 96.0), (b"wdth", 60.0), (b"wght", 650.0)]);
    let cap = font.font.metrics().1.cap_height;
    let mut paint = Paint::new(Color4f::new(1.0, 1.0, 1.0, 1.0), None);
    paint.set_anti_alias(true);
    for (index, character) in DRUM.chars().enumerate().take(FLAPS - PAINTS) {
        let line = Glyphs::new(character.encode_utf8(&mut [0; 4]), &font);
        // Wide letters are drawn narrower, as on the real flaps.
        let squeeze = (LETTER.width * 0.86 / line.width.max(1.0)).min(1.0);
        let canvas = surface.canvas();
        canvas.save();
        canvas.translate((
            (index % 8) as f32 * LETTER.width + (LETTER.width - line.width * squeeze) / 2.0,
            (index / 8) as f32 * LETTER.height + (LETTER.height + cap) / 2.0,
        ));
        canvas.scale((squeeze, 1.0));
        line.draw(canvas, Point::default(), &font, &paint);
        canvas.restore();
    }
    let mut levels = vec![surface.image_snapshot()];
    for level in 1..5 {
        let (width, height) = (size.0 >> level, size.1 >> level);
        let mut half = surfaces::raster_n32_premul((width, height))?;
        half.canvas().draw_image_rect_with_sampling_options(
            &levels[level - 1],
            None,
            Rect::from_iwh(width, height),
            SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
            &Paint::default(),
        );
        levels.push(half.image_snapshot());
    }
    Some(levels)
}

/// Runs the drums and draws all of them with one shader.
pub struct FlapBoardScene {
    message: FlapMessage,
    /// Flaps jump to their place and nothing changes by itself.
    pub is_still: bool,
    pub clatter: Clatter,
    grid: FlapGrid,
    flaps: Vec<Flap>,
    shown_for: f32,
    /// A message somebody typed stays until they ask for the next one.
    is_held: bool,
    place: usize,
    program: Option<ShaderFunction>,
    letters: Option<Vec<Image>>,
}

impl FlapBoardScene {
    pub fn new() -> Self {
        Self {
            message: FlapMessage::Departures,
            is_still: false,
            clatter: Clatter::default(),
            grid: FlapGrid::new(0.0, 0.0),
            flaps: Vec::new(),
            shown_for: 0.0,
            is_held: false,
            place: 0,
            program: ShaderFunction::new(SHADER)
                .inspect_err(|error| eprintln!("the flaps do not compile: {error}"))
                .ok(),
            letters: letters(),
        }
    }

    /// What a screen reader says the board shows.
    pub fn spoken(&self) -> String {
        self.message.spoken()
    }

    pub fn show_words(&mut self, text: String) {
        self.show(FlapMessage::Words(text), true);
    }

    pub fn show_next(&mut self) {
        self.place += 1;
        self.show(FlapMessage::program(self.place), false);
    }

    fn show(&mut self, message: FlapMessage, is_held: bool) {
        self.message = message;
        self.is_held = is_held;
        self.shown_for = 0.0;
        self.aim();
    }

    /// Sends the drum under the pointer once around.
    pub fn spin(&mut self, point: Point) {
        if self.is_still {
            return;
        }
        if let Some(flap) = (self.grid.index_at(point)).and_then(|index| self.flaps.get_mut(index))
        {
            flap.spin();
        }
    }

    fn aim(&mut self) {
        let (columns, rows) = (self.grid.columns, self.grid.rows);
        let lines = self.message.lines(columns, rows, minutes_now());
        for (index, (flap, character)) in
            (self.flaps.iter_mut().zip(lines.into_iter().flatten())).enumerate()
        {
            let target = place(character);
            if self.is_still {
                *flap = Flap::new(target);
            } else {
                // Row after row, as the wires of a real board are read out.
                let (row, column) = (index / columns, index % columns);
                flap.turn(target, row as f32 * 0.2 + column as f32 * 0.012);
            }
        }
    }

    fn step(&mut self, width: f32, height: f32, delta: f32) {
        let grid = FlapGrid::new(width, height);
        if grid != self.grid || self.flaps.is_empty() {
            let count = grid.columns * grid.rows;
            let is_new = (grid.columns, grid.rows) != (self.grid.columns, self.grid.rows)
                || self.flaps.is_empty();
            self.grid = grid;
            if is_new {
                self.flaps = (0..count)
                    .map(|_| {
                        let number = RandomState::new().build_hasher().finish();
                        Flap::new((number % FLAPS as u64) as usize)
                    })
                    .collect();
                self.aim();
            }
        }
        let landed: usize = (self.flaps.iter_mut()).map(|flap| flap.step(delta)).sum();
        self.clatter.play(landed);
        self.shown_for += delta;
        if self.shown_for > 12.0 && !self.is_held && !self.is_still {
            self.show_next();
        }
    }

    fn flap_shader(&self, scale: f32) -> Option<Shader> {
        let grid = &self.grid;
        // Falls like a hinged plate: slow to let go, fast at the bottom.
        let states: Vec<u8> = (self.flaps.iter())
            .flat_map(|flap| {
                let angle = (flap.phase.powf(1.7) * 255.0).ceil();
                [flap.shown as u8, flap.next() as u8, angle as u8, 255]
            })
            .collect();
        let info = ImageInfo::new(
            (grid.columns as i32, grid.rows as i32),
            ColorType::RGBA8888,
            AlphaType::Opaque,
            None,
        );
        let states = images::raster_from_data(&info, Data::new_copy(&states), grid.columns * 4)?;
        // The two pictures whose letters are nearest in size, and how far it is from one to the other.
        let letters = self.letters.as_ref()?;
        let shrink = (LETTER.width / grid.cell.width).max(LETTER.height / grid.cell.height) / scale;
        let level = shrink.log2().clamp(0.0, (letters.len() - 1) as f32);
        let near = (level as usize).min(letters.len() - 2);
        let letters_at =
            |level: usize| sampler(&letters[level], FilterMode::Linear, TileMode::Clamp, None);
        self.program.as_ref()?.shader(
            &[
                ("origin", &[grid.frame.left, grid.frame.top]),
                (
                    "pitch",
                    &[grid.cell.width + GAP.width, grid.cell.height + GAP.height],
                ),
                ("cell", &[grid.cell.width, grid.cell.height]),
                ("grid", &[grid.columns as f32, grid.rows as f32]),
                ("pixel", &[1.0 / scale]),
                ("firstPaint", &[(FLAPS - PAINTS) as f32]),
                (
                    "letter",
                    &[1.0, 2.0].map(|shrink: f32| LETTER.width / ((1 << near) as f32 * shrink)),
                ),
                ("blend", &[level - near as f32]),
            ],
            &[
                sampler(&states, FilterMode::Nearest, TileMode::Clamp, None)?,
                letters_at(near)?,
                letters_at(near + 1)?,
            ],
        )
    }
}

/// SwiftUI starts the wall behind the title bar.
const TITLE_BAR: f32 = 52.0;

/// Draws the wall behind the whole page, and on it the box that the flaps of a stage of `size` hang in.
pub fn draw_wall(context: &CanvasContext, size: (f32, f32), is_dark: bool) {
    let canvas = context.canvas;
    let gray = |value: f32| Color4f::new(value, value, value, 1.0);
    let white = |a: f32| Color4f::new(1.0, 1.0, 1.0, a);
    let color = |r, g, b| Color4f::new(r, g, b, 1.0);
    let (wall, housing, shade) = match is_dark {
        true => (
            [color(0.09, 0.08, 0.08), color(0.03, 0.03, 0.04)],
            [gray(0.13), gray(0.07)],
            0.7,
        ),
        false => (
            [color(0.95, 0.91, 0.82), color(0.84, 0.77, 0.65)],
            [gray(0.3), gray(0.2)],
            0.35,
        ),
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true).set_dither(true);
    let page = Rect::new(0.0, -TITLE_BAR, context.width, context.height);
    paint.set_shader(downwards(page, &wall));
    canvas.draw_rect(page, &paint);
    if size.0 <= 0.0 || size.1 <= 0.0 {
        return;
    }

    let frame = FlapGrid::new(size.0, size.1)
        .frame
        .with_outset((14.0, 14.0));
    let whole = |edge: f32| (edge * context.scale).round() / context.scale;
    let frame = Rect::new(
        whole(frame.left),
        whole(frame.top),
        whole(frame.right),
        whole(frame.bottom),
    );
    let shape = |inset: f32| {
        let radius = 14.0 - inset;
        let edge = RRect::new_rect_xy(frame.with_inset((inset, inset)), radius, radius);
        bk::style::continuous_corner(radius).smoothed_path(edge)
    };
    let mut shadow = Paint::new(Color4f::new(0.0, 0.0, 0.0, shade), None);
    shadow.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 22.0, None));
    canvas.save();
    canvas.translate((0.0, 14.0));
    canvas.draw_path(&shape(0.0), &shadow);
    canvas.restore();
    paint.set_shader(downwards(frame, &housing));
    canvas.draw_path(&shape(0.0), &paint);
    paint.set_shader(downwards(frame, &[white(0.35), white(0.04)]));
    canvas.save();
    canvas.clip_path(&shape(1.0), ClipOp::Difference, true);
    canvas.draw_path(&shape(0.0), &paint);
    canvas.restore();
}

/// A gradient from the top of `frame` to its bottom.
fn downwards(frame: Rect, colors: &[Color4f]) -> Option<Shader> {
    let colors = Colors::new_evenly_spaced(colors, TileMode::Clamp, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    let ends = ((0.0, frame.top), (0.0, frame.bottom));
    shaders::linear_gradient(ends, &gradient, None)
}

impl Drawing for FlapBoardScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.step(context.width, context.height, delta);
        if let Some(shader) = self.flap_shader(context.scale) {
            let mut paint = Paint::default();
            paint.set_shader(shader).set_color(Color::BLACK);
            // A flap that falls towards the eye reaches over the edge of its cell.
            let reach = self.grid.cell.width * 0.3;
            let area = self.grid.frame.with_outset((reach, 3.0));
            context.canvas.draw_rect(area, &paint);
        }
    }
}

const SHADER: &str = "
uniform shader states;   // For each cell, in bytes: the flap that shows, the one that comes, how far it has fallen.
uniform shader lettersNear;
uniform shader lettersFar;
uniform float2 origin;
uniform float2 pitch;
uniform float2 cell;
uniform float2 grid;
uniform float pixel;
uniform float firstPaint;
uniform float2 letter;   // Width of a letter in the two pictures.
uniform float blend;

float3 paint(float index) {
    if (index < 0.5) return float3(0.86, 0.17, 0.14);
    if (index < 1.5) return float3(0.96, 0.47, 0.11);
    if (index < 2.5) return float3(0.98, 0.78, 0.18);
    if (index < 3.5) return float3(0.16, 0.62, 0.36);
    if (index < 4.5) return float3(0.13, 0.38, 0.78);
    if (index < 5.5) return float3(0.48, 0.25, 0.62);
    return float3(0.93, 0.91, 0.86);
}

float box(float2 p, float2 size, float corner) {
    float2 q = abs(p) - size + corner;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - corner;
}

float plateEdge(float2 p) {
    float2 size = cell / 2.0;
    float edge = box(p, size, cell.x * 0.09);
    // The slit between the halves, and the notches where the axle goes in.
    edge = max(edge, 0.55 - abs(p.y));
    return max(edge, min(cell.x * 0.06 - (size.x - abs(p.x)), cell.y * 0.045 - abs(p.y)));
}

float coverage(float edge, float right, float down) {
    return saturate(0.5 - edge / max(abs(right - edge) + abs(down - edge), 1e-4));
}

// The colour of a flap at `p`, from the middle of its cell.
float3 plateColor(float2 p, float index) {
    float height = p.y / cell.y;  // -0.5 to 0.5
    float flap = floor(index + 0.5);
    float3 color;
    if (flap >= firstPaint) {
        color = paint(flap - firstPaint);
    } else {
        float2 uv = saturate(p / cell + 0.5) + float2(mod(flap, 8.0), floor(flap / 8.0));
        float2 shape = float2(1.0, 200.0 / 128.0);
        float ink = mix(float(lettersNear.eval(uv * shape * letter.x).r),
                        float(lettersFar.eval(uv * shape * letter.y).r), blend);
        color = mix(float3(0.135, 0.135, 0.145), float3(0.97, 0.94, 0.86), ink);
    }
    // Light from above: each half is a little brighter at its top.
    return color * (1.1 - 0.32 * fract(height < 0.0 ? (height + 0.5) * 2.0 : height * 2.0));
}

// The flap that shows, the one that comes, and the angle of the falling half.
float3 stateAt(float2 at) {
    return float3(states.eval(at + 0.5).rgb) * float3(255.0, 255.0, 3.14159265);
}

// A cell at rest: behind a falling flap the next one shows above, and the old one stays below.
float4 resting(float2 p, float3 state) {
    float2 right = p + float2(pixel, 0.0);
    float2 down = p + float2(0.0, pixel);
    bool upper = p.y < 0.0;
    float angle = state.z;
    float3 color = plateColor(p, upper && angle > 0.0 ? state.y : state.x);
    if (angle > 0.0) {
        float open = saturate(angle / 1.5707963);
        float closing = saturate(angle / 1.5707963 - 1.0);
        color *= upper ? mix(0.35, 1.0, open) : 1.0 - 0.55 * closing;
    }
    float inside = coverage(plateEdge(p), plateEdge(right), plateEdge(down));
    // The dark opening the flaps hang in.
    float2 size = cell / 2.0 + 1.5;
    float corner = cell.x * 0.1;
    float cover = coverage(box(p, size, corner), box(right, size, corner), box(down, size, corner));
    return float4(saturate(mix(float3(0.02), color, inside)) * cover, cover);
}

// Where on the falling half the eye looks: one half swings around the middle line, and what is nearer looks larger.
float2 unproject(float2 d, float angle) {
    float depth = sin(angle) / (cell.y * 2.6);
    float r = d.y / (d.y * depth - cos(angle));
    float2 p = float2(d.x * (1.0 - r * depth), angle < 1.5707963 ? -r : r);
    // Behind the hinge or past the end of the plate there is nothing.
    return r < 0.0 || r > cell.y / 2.0 + 1.0 ? float2(1e5) : p;
}

float4 falling(float2 d, float3 state) {
    float angle = state.z;
    if (angle <= 0.0) return float4(0.0);
    float2 p = unproject(d, angle);
    if (abs(p.x) > cell.x / 2.0 + 1.0) return float4(0.0);
    bool front = angle < 1.5707963;
    float3 color = plateColor(p, front ? state.x : state.y);
    // The front turns away from the light, the back turns into it.
    color *= front ? 1.0 - 0.6 * sin(angle) : 1.0 + 0.45 * sin(angle);
    float2 right = unproject(d + float2(pixel, 0.0), angle);
    float2 down = unproject(d + float2(0.0, pixel), angle);
    float inside = coverage(plateEdge(p), plateEdge(right), plateEdge(down));
    return float4(saturate(color * inside), inside);
}

half4 main(float2 position) {
    float2 gap = pitch - cell;
    float2 at = clamp(floor((position - origin + gap / 2.0) / pitch), float2(0.0), grid - 1.0);
    float2 d = position - origin - at * pitch - cell / 2.0;
    float4 color = resting(d, stateAt(at));
    // The neighbours' flaps lean over from both sides.
    for (int side = -1; side <= 1; side++) {
        float column = at.x + float(side);
        if (column < 0.0 || column >= grid.x) continue;
        float3 state = stateAt(float2(column, at.y));
        float4 over = falling(d - float2(float(side) * pitch.x, 0.0), state);
        color = over + color * (1.0 - over.a);
    }
    return half4(color);
}
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flaps_pass_every_step_of_the_drum() {
        assert_eq!(DRUM.chars().count(), FLAPS);
        let mut flap = Flap::new(place('Y'));
        flap.turn(place('0'), 0.1);
        assert_eq!(flap.step(0.2), 0);
        let mut seen = String::new();
        while flap.remaining > 0 {
            if flap.step(1.0 / 60.0) > 0 {
                seen.extend(DRUM.chars().nth(flap.shown));
            }
        }
        assert_eq!((seen.as_str(), flap.phase), ("Z0", 0.0));

        // Backwards means nearly once around, and so does a target it has just left.
        flap.turn(place('Z'), 0.0);
        assert_eq!(flap.remaining, FLAPS - 1);
        flap.step(0.01);
        flap.turn(place('0'), 0.0);
        assert_eq!(flap.remaining, FLAPS);
    }

    #[test]
    fn messages_fill_any_grid() {
        assert_eq!((place('é'), place('漢')), (place('E'), 0));
        assert!(place('🟥') > 0);
        let mut messages: Vec<_> = (0..4).map(FlapMessage::program).collect();
        messages.extend(
            ["", "incomprehensibilities at the end"].map(|text| FlapMessage::Words(text.into())),
        );
        for (width, height) in [(1.0, 1.0), (360.0, 300.0), (770.0, 560.0), (2500.0, 700.0)] {
            let grid = FlapGrid::new(width, height);
            assert!(grid.columns * grid.rows <= 230);
            for message in &messages {
                let lines = message.lines(grid.columns, grid.rows, 23 * 60 + 41);
                assert_eq!(lines.len(), grid.rows);
                assert!(lines.iter().all(|line| line.len() == grid.columns));
            }
        }
        let lines = FlapMessage::Departures.lines(23, 10, 23 * 60 + 41);
        let text: Vec<String> = lines.iter().map(|line| line.iter().collect()).collect();
        assert_eq!(text[0], "Departures        23:41");
        assert_eq!(text[2], "🟦 23:45 Northhaven    3");
        assert_eq!(text[5], "🟦 00:02 Port Alder    7");
        assert!(minutes_now() < 24 * 60);
    }

    #[test]
    fn a_falling_flap_is_drawn() {
        let mut stage = surfaces::raster_n32_premul((400, 300)).unwrap();
        let mut scene = FlapBoardScene::new();
        scene.is_still = true;
        scene.show_words("ABC".into());
        scene.step(400.0, 300.0, 0.0);
        for (index, flap) in scene.flaps.iter_mut().enumerate() {
            (flap.phase, flap.remaining) = (index as f32 / 60.0 % 1.0, 3);
        }
        let mut paint = Paint::default();
        paint.set_shader(scene.flap_shader(1.0).expect("the shader binds"));
        stage.canvas().draw_paint(&paint);
        if let Some(path) = std::env::var_os("SHOT") {
            let image = stage.image_snapshot();
            let png = image.encode(None, skia_safe::EncodedImageFormat::PNG, None);
            std::fs::write(path, png.unwrap().as_bytes()).unwrap();
        }
    }
}

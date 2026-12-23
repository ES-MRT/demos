//! A headline whose letters swell, flee or follow, in rows that always fill the poster.

use std::f32::consts::TAU;

use bk::canvas::CanvasContext;
use skia_safe::{
    Color4f, FontHinting, Matrix, Paint, Path, PathFillType, PathVerb, Point, Rect, Vector,
};

use crate::color_mix::mix;
use crate::gpu::Drawing;
use crate::system_type::{Face, Glyphs, SystemFont};

/// The corners sit where the system font's axes bend, so mixing them is close to the font's own result.
const WEIGHTS: [f32; 3] = [1.0, 400.0, 1000.0];
const WIDTHS: [f32; 5] = [30.0, 60.0, 100.0, 120.0, 150.0];

/// The system font at every corner, 1000 points large.
struct Corners {
    fonts: Vec<skia_safe::Font>,
    cap_height: f32,
}

impl Corners {
    fn new() -> Self {
        let places = WEIGHTS
            .iter()
            .flat_map(|weight| WIDTHS.iter().map(move |width| (*weight, *width)));
        let fonts: Vec<_> = places
            .map(|(weight, width)| corner_font(weight, width))
            .collect();
        Self {
            cap_height: (fonts.first()).map_or(0.7, |font| font.metrics().1.cap_height / 1000.0),
            fonts,
        }
    }
}

fn corner_font(weight: f32, width: f32) -> skia_safe::Font {
    let axes = [(b"wght", weight), (b"wdth", width), (b"opsz", 96.0)];
    let mut font = Face::Sans.font(1000.0, &axes).font;
    font.set_hinting(FontHinting::None);
    font
}

/// A letter's outline at the corners of the font's design space, in units of the font size.
struct LetterMaster {
    name: char,
    verbs: Vec<PathVerb>,
    outlines: Vec<Vec<Point>>,
    advances: Vec<f32>,
}

impl LetterMaster {
    /// `None` for a character that the system font does not draw, or not the same way at every corner.
    fn new(name: char, corners: &Corners) -> Option<Self> {
        let paths = (corners.fonts.iter())
            .map(|font| match font.unichar_to_glyph(name as i32) {
                0 => None,
                glyph => Some(font.get_path(glyph).unwrap_or_default()),
            })
            .collect::<Option<Vec<Path>>>()?;
        let fullest = paths.iter().max_by_key(|path| path.verbs().len())?;
        let mut master = Self {
            name,
            verbs: fullest.verbs().to_vec(),
            outlines: Vec::new(),
            advances: Vec::new(),
        };
        for (path, font) in paths.iter().zip(&corners.fonts) {
            let points = full_points(path, &master.verbs)?;
            (master.outlines).push(points.into_iter().map(|point| point * 0.001).collect());
            let mut advance = [0.0];
            font.get_widths(&[font.unichar_to_glyph(name as i32)], &mut advance);
            master.advances.push(advance[0] / 1000.0);
        }
        Some(master)
    }

    fn advance(&self, weight: f32, width: f32) -> f32 {
        (shares(weight, width).iter())
            .map(|(corner, share)| self.advances[*corner] * share)
            .sum()
    }

    fn path(&self, weight: f32, width: f32, transform: &Matrix) -> Path {
        let shares = shares(weight, width);
        let points: Vec<Point> = (0..self.outlines[0].len())
            .map(|index| {
                let mixed = shares
                    .iter()
                    .fold(Point::default(), |sum, (corner, share)| {
                        sum + self.outlines[*corner][index] * *share
                    });
                transform.map_point(mixed)
            })
            .collect();
        Path::raw(&points, &self.verbs, &[], PathFillType::Winding, true)
    }
}

/// The points of `path` for `verbs`. Skia leaves out a line whose ends meet, as an Å has at some corners.
fn full_points(path: &Path, verbs: &[PathVerb]) -> Option<Vec<Point>> {
    let mut own_verbs = path.verbs().iter().peekable();
    let mut own_points = path.points().iter();
    let mut points: Vec<Point> = Vec::new();
    for verb in verbs {
        if own_verbs.next_if(|own| *own == verb).is_some() {
            let count = match verb {
                PathVerb::Move | PathVerb::Line => 1,
                PathVerb::Quad | PathVerb::Conic => 2,
                PathVerb::Cubic => 3,
                PathVerb::Close => 0,
            };
            points.extend(own_points.by_ref().take(count));
        } else if *verb == PathVerb::Line {
            points.push(*points.last()?);
        } else {
            return None;
        }
    }
    own_verbs.next().is_none().then_some(points)
}

/// The four corners around a weight and width, and how much of each.
fn shares(weight: f32, width: f32) -> [(usize, f32); 4] {
    let place = |value: f32, stops: &[f32]| {
        let inner = &stops[..stops.len() - 1];
        let index = inner.iter().rposition(|stop| *stop <= value).unwrap_or(0);
        let share = (value - stops[index]) / (stops[index + 1] - stops[index]);
        (index, share.clamp(0.0, 1.0))
    };
    let (row, down) = place(weight, &WEIGHTS);
    let (column, across) = place(width, &WIDTHS);
    let corner = row * WIDTHS.len() + column;
    let below = corner + WIDTHS.len();
    [
        (corner, (1.0 - down) * (1.0 - across)),
        (corner + 1, (1.0 - down) * across),
        (below, down * (1.0 - across)),
        (below + 1, down * across),
    ]
}

#[derive(Clone, Copy, Default)]
struct Spring {
    value: f32,
    velocity: f32,
}

impl Spring {
    /// Small fixed steps give the same motion at any frame rate. Without `steps` it is there at once.
    fn pull(&mut self, target: f32, steps: Option<usize>) {
        let Some(steps) = steps else {
            *self = Self {
                value: target,
                velocity: 0.0,
            };
            return;
        };
        for _ in 0..steps {
            self.velocity += ((target - self.value) * 130.0 - self.velocity * 15.0) / 240.0;
            self.value += self.velocity / 240.0;
        }
    }
}

struct Letter {
    master: LetterMaster,
    row: usize,
    heat: Spring,
    swell: Spring,
    x: Spring,
    y: Spring,
    lean: Spring,
    weight: f32,
    width: f32,
    center: Point,
    /// From units of the font size to the poster.
    transform: Matrix,
}

impl Letter {
    fn new(master: LetterMaster, row: usize) -> Self {
        Self {
            master,
            row,
            heat: Spring::default(),
            swell: Spring::default(),
            x: Spring::default(),
            y: Spring::default(),
            lean: Spring::default(),
            weight: 400.0,
            width: 100.0,
            center: Point::default(),
            transform: Matrix::new_identity(),
        }
    }

    fn path(&self) -> Path {
        (self.master).path(self.weight, self.width, &self.transform)
    }

    /// Its width when the letters of the row start from `base`.
    fn width_from(&self, base: f32) -> f32 {
        (base + 85.0 * self.swell.value).clamp(30.0, 150.0)
    }
}

/// What the letters near the pointer do.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Swell,
    Push,
    Pull,
}

impl Mode {
    pub const ALL: [(&str, Self); 3] = [
        ("Swell", Self::Swell),
        ("Push", Self::Push),
        ("Pull", Self::Pull),
    ];
}

const MARGIN: f32 = 28.0;

/// One word a row, and short words together when there are more than three.
fn rows(text: &str) -> Vec<String> {
    let text = text.to_uppercase();
    let words: Vec<&str> = text.split_whitespace().collect();
    let length = |word: &str| word.chars().count();
    let goal = match words.len() {
        ..=3 => 0,
        _ => (words.iter().map(|word| length(word)).sum::<usize>() / 3).max(5),
    };
    words.into_iter().fold(Vec::new(), |mut rows, word| {
        match rows.last_mut() {
            Some(last) if length(last) + length(word) <= goal => last.push_str(word),
            _ => rows.push(word.to_owned()),
        }
        rows
    })
}

/// The colour of the poster, also behind the controls.
pub fn paper(is_dark: bool) -> [f32; 3] {
    match is_dark {
        true => [0.07, 0.05, 0.13],
        false => [1.0, 0.77, 0.12],
    }
}

/// Lays the words out as rows that always fill the poster, and moves the letters.
pub struct MagneticTypeScene {
    corners: Corners,
    note: SystemFont,
    letters: Vec<Letter>,
    text: String,
    pub mode: Mode,
    pub is_dark: bool,
    /// Without motion the letters go straight to where they would come to rest.
    pub is_still: bool,
    pub pointer: Option<Point>,
    /// The letter that keyboard and screen reader users have moved the pull to.
    pub spot: Option<usize>,
    time: f32,
    remainder: f32,
}

impl MagneticTypeScene {
    pub fn new() -> Self {
        Self {
            corners: Corners::new(),
            note: Face::Sans.font(12.0, &[(b"opsz", 17.0), (b"wght", 590.0)]),
            letters: Vec::new(),
            text: String::new(),
            mode: Mode::Swell,
            is_dark: false,
            is_still: false,
            pointer: None,
            spot: None,
            time: 0.0,
            remainder: 0.0,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        if text == self.text {
            return;
        }
        text.clone_into(&mut self.text);
        self.letters = (rows(text).iter().enumerate())
            .flat_map(|(row, word)| word.chars().map(move |character| (row, character)))
            .filter_map(|(row, character)| {
                Some(Letter::new(
                    LetterMaster::new(character, &self.corners)?,
                    row,
                ))
            })
            .collect();
    }

    /// Moves the pull to the letter `step` places on.
    pub fn move_spot(&mut self, step: isize) {
        if let Some(last) = self.letters.len().checked_sub(1) {
            let next = |spot: usize| spot.saturating_add_signed(step).min(last);
            self.spot = Some(self.spot.map_or(0, next));
        }
    }

    /// What a screen reader says the poster shows.
    pub fn spoken(&self) -> String {
        match self.spot.and_then(|spot| self.letters.get(spot)) {
            Some(letter) => format!("{}, {} is largest", self.text, letter.master.name),
            None => self.text.clone(),
        }
    }

    fn step(&mut self, width: f32, height: f32, delta: f32) {
        self.time += delta;
        self.remainder += delta * 240.0;
        let steps = self.remainder as usize;
        self.remainder -= steps as f32;
        for _ in 0..if self.is_still { 12 } else { 1 } {
            self.lay_out(width, height);
            self.aim(width, height, (!self.is_still).then_some(steps));
        }
        self.lay_out(width, height);
    }

    /// Finds how strongly each letter is pulled, and gives its springs their targets.
    fn aim(&mut self, width: f32, height: f32, steps: Option<usize>) {
        let reach = (width.min(height) * 0.42).max(110.0);
        let time = self.time;
        // Push and Pull have an unseen pointer wander about instead of a wave.
        let ghost = Point::new(
            width * (0.5 + 0.42 * (time * 0.7 + 0.6).sin()),
            height * (0.5 + 0.3 * (time * 1.1).sin()),
        );
        let is_swelling = self.mode == Mode::Swell;
        let (shift, slant) = match self.mode {
            Mode::Swell => (0.0, 0.0),
            Mode::Push => (1.0, 0.5),
            Mode::Pull => (-0.8, -0.5),
        };
        let source = (self.spot)
            .and_then(|spot| self.letters.get(spot))
            .map(|letter| letter.center)
            .or(self.pointer)
            .or((!is_swelling).then_some(ghost));
        for letter in &mut self.letters {
            let mut away = Vector::default();
            let mut distance = 0.0;
            let strength = match source {
                Some(source) => {
                    away = letter.center - source;
                    distance = away.length();
                    away *= 1.0 / distance.max(1.0);
                    (-(distance / reach).powi(2)).exp()
                }
                None => {
                    let along = (letter.center.x + letter.center.y * 0.5) / width.max(1.0);
                    let wave = ((along - time / 3.6) * TAU).cos();
                    0.95 * ((1.0 + wave) / 2.0).powf(2.4)
                }
            };
            // At the pointer itself there is no direction, so the move fades out there.
            let shift = shift * strength * distance.min(reach * 0.4);
            let swell = if is_swelling { strength } else { 0.5 };
            letter.heat.pull(strength, steps);
            letter.swell.pull(swell, steps);
            letter.x.pull(away.x * shift, steps);
            letter.y.pull(away.y * shift, steps);
            letter.lean.pull(away.x * strength * slant, steps);
        }
    }

    fn lay_out(&mut self, width: f32, height: f32) {
        let area = Rect::new(MARGIN, MARGIN + 14.0, width - MARGIN, height - MARGIN);
        if self.letters.is_empty() || area.width() <= 40.0 || area.height() <= 40.0 {
            return;
        }
        let cap = self.corners.cap_height;
        let gap = (area.height() * 0.03).min(16.0);
        // A row whose letters are all unknown to the font leaves its place empty.
        let count = self.letters.last().map_or(0, |letter| letter.row) + 1;
        let mut rows: Vec<Vec<&mut Letter>> = (0..count).map(|_| Vec::new()).collect();
        for letter in &mut self.letters {
            rows[letter.row].push(letter);
        }

        // A row with swollen letters takes some height from the others.
        let share = |row: &Vec<&mut Letter>| {
            let swell: f32 = row.iter().map(|letter| letter.swell.value).sum();
            1.0 + 0.9 * (swell / row.len().max(1) as f32).max(0.0)
        };
        let shares: f32 = rows.iter().map(share).sum();
        let gaps = gap * (count - 1) as f32;
        let sizes: Vec<f32> = (rows.iter())
            .map(|row| {
                let narrowest: f32 = (row.iter())
                    .map(|letter| letter.master.advance(1000.0, 44.0))
                    .sum();
                ((area.height() - gaps) * share(row) / shares / cap)
                    .min(area.width() / narrowest.max(0.1))
            })
            .collect();
        let used = sizes.iter().sum::<f32>() * cap + gaps;
        let mut baseline = area.top + (area.height() - used) / 2.0;

        for (mut row, size) in rows.into_iter().zip(sizes) {
            if row.is_empty() {
                continue;
            }
            baseline += size * cap;
            for letter in &mut row {
                letter.weight = (170.0 + 830.0 * letter.swell.value).clamp(1.0, 1000.0);
            }
            let total = |base: f32| -> f32 {
                let advances = row.iter().map(|letter| {
                    let width = letter.width_from(base);
                    letter.master.advance(letter.weight, width) * size
                });
                advances.sum()
            };
            // Wider letters always make a wider row, so halving the range finds the base width.
            let (mut low, mut high) = (-60.0, 150.0);
            for _ in 0..14 {
                let middle = (low + high) / 2.0;
                if total(middle) < area.width() {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            let slack = area.width() - total(low);
            let (space, mut x) = match row.len() {
                1 => (0.0, area.left + slack / 2.0),
                count => (slack / (count - 1) as f32, area.left),
            };
            for letter in &mut row {
                letter.width = letter.width_from(low);
                let advance = letter.master.advance(letter.weight, letter.width) * size;
                letter.center = Point::new(x + advance / 2.0, baseline - size * cap / 2.0);
                // Leans around the middle of the letter, not its foot.
                let lean = letter.lean.value * size;
                letter.transform = Matrix::new_all(
                    size,
                    -lean,
                    x + letter.x.value - lean * cap / 2.0,
                    0.0,
                    size,
                    baseline + letter.y.value,
                    0.0,
                    0.0,
                    1.0,
                );
                x += advance + space;
            }
            baseline += gap;
        }
    }
}

impl Drawing for MagneticTypeScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.step(context.width, context.height, delta);
        // Both ends of a letter's colour stand out from the paper, so every mix of them does too.
        let (ink, hot) = match self.is_dark {
            true => ([1.0, 0.33, 0.2], [1.0, 0.88, 0.62]),
            false => ([0.1, 0.05, 0.07], [0.84, 0.07, 0.14]),
        };
        let [ink, hot] = [ink, hot].map(|[r, g, b]| Color4f::new(r, g, b, 1.0));
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        // Letters that swell lie on top of the ones they lean on.
        let mut order: Vec<&Letter> = self.letters.iter().collect();
        order.sort_by(|one, other| one.heat.value.total_cmp(&other.heat.value));
        for letter in &order {
            let color = mix(ink, hot, letter.heat.value.clamp(0.0, 1.0));
            paint.set_color4f(color, None);
            context.canvas.draw_path(&letter.path(), &paint);
        }
        let Some(peak) = order.last() else { return };
        // The settings of the largest letter, as on a type specimen.
        paint.set_color4f(if self.is_dark { hot } else { ink }, None);
        let notes = [
            (format!("Weight {}", peak.weight as i32), 0.0),
            (peak.master.name.to_string(), 0.5),
            (format!("Width {}", peak.width as i32), 1.0),
        ];
        for (text, anchor) in notes {
            let line = Glyphs::with_monospaced_digits(&text, &self.note);
            let x = MARGIN + (context.width - 2.0 * MARGIN - line.width) * anchor;
            line.draw(context.canvas, Point::new(x, 25.0), &self.note, &paint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "macos")]
    fn mixed_letters_match_the_font() {
        let corners = Corners::new();
        assert!((corners.cap_height - 0.704_59).abs() < 0.001);
        for character in "AGMRS8&".chars() {
            let master = LetterMaster::new(character, &corners).unwrap();
            for (weight, width) in [(400.0, 120.0), (150.0, 45.0), (700.0, 90.0), (900.0, 140.0)] {
                let font = corner_font(weight, width);
                let mut real = [0.0];
                font.get_widths(&[font.unichar_to_glyph(character as i32)], &mut real);
                assert!((master.advance(weight, width) - real[0] / 1000.0).abs() < 0.02);
            }
        }
        for character in "ÄÖÜÑÉÅÇ$%€".chars() {
            let master = LetterMaster::new(character, &corners).unwrap();
            let count = master.outlines[0].len();
            assert!(master.outlines.iter().all(|points| points.len() == count));
        }
    }

    #[test]
    fn poster_rows_always_fill_the_width() {
        assert_eq!(rows(" come  closer "), ["COME", "CLOSER"]);
        assert_eq!(
            rows("a tale of two big cities"),
            ["ATALE", "OFTWO", "BIG", "CITIES"]
        );
        assert!(rows("").is_empty());
        let mut scene = MagneticTypeScene::new();
        scene.set_text("Come Closer 👩‍🚀");
        scene.is_still = true;
        for x in [100.0, 400.0, 700.0] {
            scene.pointer = Some(Point::new(x, 200.0));
            scene.step(800.0, 560.0, 0.0);
            let mut bounds = Rect::default();
            for letter in scene.letters.iter().filter(|letter| letter.row == 1) {
                bounds.join(letter.path().bounds());
            }
            assert!(bounds.left >= MARGIN - 1.0 && bounds.right <= 800.0 - MARGIN + 1.0);
            assert!(bounds.width() > 800.0 - MARGIN * 2.0 - 60.0);
        }
        scene.move_spot(1);
        scene.move_spot(1);
        assert!(scene.spoken().ends_with(", O is largest"));
    }
}

//! The system's variable faces at any weight and width, and text shaped with them: what Core Text gives the Swift demo.

use std::cell::OnceCell;

use bk::canvas::{Canvas, CanvasContext};
use bk::prelude::*;
use skia_safe::font::Edging;
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::shaper::run_handler::{Buffer, RunInfo};
use skia_safe::shaper::{Feature, RunHandler, Shaper};
use skia_safe::{
    Canvas as SkCanvas, FontArguments, FontHinting, FontMgr, FontStyle, GlyphId, Paint, Point,
    Typeface, shapers,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Sans,
    Serif,
    SerifItalic,
}

thread_local! {
    static TYPEFACES: [OnceCell<Typeface>; 3] = const { [const { OnceCell::new() }; 3] };
}

impl Face {
    fn typeface(self) -> Typeface {
        TYPEFACES.with(|typefaces| typefaces[self as usize].get_or_init(|| self.load()).clone())
    }

    fn load(self) -> Typeface {
        let (file, families, style) = match self {
            Self::Sans => ("SFNS.ttf", ["Inter", "sans-serif"], FontStyle::normal()),
            Self::Serif => ("NewYork.ttf", ["Noto Serif", "serif"], FontStyle::normal()),
            Self::SerifItalic => (
                "NewYorkItalic.ttf",
                ["Noto Serif", "serif"],
                FontStyle::italic(),
            ),
        };
        let manager = FontMgr::new();
        // The system hides its own faces from a search by name.
        std::fs::read(format!("/System/Library/Fonts/{file}"))
            .ok()
            .and_then(|bytes| manager.new_from_bytes(&bytes, None))
            .or_else(|| {
                (families.iter()).find_map(|family| manager.match_family_style(family, style))
            })
            .or_else(|| manager.legacy_make_typeface(None, style))
            .unwrap_or_else(|| skia_safe::Font::default().typeface())
    }

    /// The face at a place in its design space; an axis that it does not have is left out.
    pub fn font(self, size: f32, axes: &[(&[u8; 4], f32)]) -> SystemFont {
        let typeface = self.typeface();
        let coordinates: Vec<Coordinate> = axes
            .iter()
            .map(|(name, value)| Coordinate {
                axis: u32::from_be_bytes(**name).into(),
                value: *value,
            })
            .collect();
        let arguments = FontArguments::new().set_variation_design_position(VariationPosition {
            coordinates: &coordinates,
        });
        let typeface = typeface
            .clone_with_arguments(&arguments)
            .unwrap_or(typeface);
        // Core Text sets New York closer than its table says.
        let closer = if self == Self::Sans { 0.0 } else { 12.0 };
        let tracking = tracking(&typeface, size)
            .zip(typeface.units_per_em())
            .map_or(0.0, |(track, em)| (track - closer) * size / em as f32);
        let mut font = skia_safe::Font::new(typeface, size);
        font.set_subpixel(true)
            .set_linear_metrics(true)
            .set_hinting(FontHinting::Slight)
            .set_edging(Edging::SubpixelAntiAlias);
        SystemFont { font, tracking }
    }
}

/// A font and the space that Apple's faces put after each letter at its size.
pub struct SystemFont {
    pub font: skia_safe::Font,
    tracking: f32,
}

/// The normal track of the `trak` table in font units, which Skia leaves out (Apple TrueType Reference Manual).
fn tracking(typeface: &Typeface, size: f32) -> Option<f32> {
    let table = typeface.copy_table_data(u32::from_be_bytes(*b"trak"))?;
    let bytes = table.as_bytes();
    let short = |at: usize| Some(i16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let long = |at: usize| Some(i32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let fixed = |at: usize| Some(long(at)? as f32 / 65536.0);
    let horizontal = short(6)? as usize;
    let tracks = short(horizontal)? as usize;
    let sizes = short(horizontal + 2)? as usize;
    let size_table = long(horizontal + 4)? as usize;
    let track = (0..tracks)
        .map(|track| horizontal + 8 + 8 * track)
        .find(|track| fixed(*track) == Some(0.0))?;
    let values = short(track + 6)? as usize;
    let stop = |index: usize| {
        Some((
            fixed(size_table + 4 * index)?,
            f32::from(short(values + 2 * index)?),
        ))
    };
    let above = (0..sizes).find(|index| stop(*index).is_some_and(|(at, _)| at >= size));
    let units = match above {
        Some(0) => stop(0)?.1,
        Some(index) => {
            let ((below, low), (above, high)) = (stop(index - 1)?, stop(index)?);
            low + (size - below) / (above - below) * (high - low)
        }
        None => stop(sizes.checked_sub(1)?)?.1,
    };
    Some(units.trunc())
}

/// Glyphs of one line, each with where it starts and the byte of the text it stands for.
#[derive(Default)]
pub struct Glyphs {
    pub ids: Vec<GlyphId>,
    pub x: Vec<f32>,
    pub bytes: Vec<usize>,
    pub width: f32,
    /// What Skia fills in for a run, before it is added to the line.
    run: (Vec<GlyphId>, Vec<Point>, Vec<u32>),
}

impl Glyphs {
    /// Shapes `text` from left to right, with kerning and ligatures.
    pub fn new(text: &str, font: &SystemFont) -> Self {
        Self::shape(text, font, &[])
    }

    /// Shapes `text` with digits of one width, as `monospacedDigit()`.
    pub fn with_monospaced_digits(text: &str, font: &SystemFont) -> Self {
        let digits = Feature {
            tag: u32::from_be_bytes(*b"tnum"),
            value: 1,
            start: 0,
            end: text.len(),
        };
        Self::shape(text, font, &[digits])
    }

    fn shape(text: &str, font: &SystemFont, features: &[Feature]) -> Self {
        let mut line = Self::default();
        let count = text.len();
        Shaper::new(None).shape_with_iterators_and_features(
            text,
            &mut Shaper::new_trivial_font_run_iterator(&font.font, count),
            &mut shapers::primitive::trivial_bidi_run_iterator(0, count),
            &mut Shaper::new_script_run_iterator(text, u32::from_be_bytes(*b"Latn").into()),
            &mut Shaper::new_trivial_language_run_iterator("en", count),
            features,
            f32::MAX,
            &mut line,
        );
        for (index, x) in line.x.iter_mut().enumerate() {
            *x += index as f32 * font.tracking;
        }
        line.width += line.ids.len() as f32 * font.tracking;
        line
    }

    /// Draws the line from `origin`, the left end of its baseline.
    pub fn draw(&self, canvas: &SkCanvas, origin: Point, font: &SystemFont, paint: &Paint) {
        let places: Vec<Point> = self.x.iter().map(|x| Point::new(*x, 0.0)).collect();
        canvas.draw_glyphs_at(&self.ids, places.as_slice(), origin, &font.font, paint);
    }
}

impl RunHandler for Glyphs {
    fn begin_line(&mut self) {}
    fn run_info(&mut self, _: &RunInfo) {}
    fn commit_run_info(&mut self) {}

    fn run_buffer(&mut self, info: &RunInfo) -> Buffer<'_> {
        let count = info.glyph_count;
        self.run = (
            vec![0; count],
            vec![Point::default(); count],
            vec![0; count],
        );
        let (glyphs, positions, clusters) = &mut self.run;
        let mut buffer = Buffer::new(glyphs, positions, Point::new(self.width, 0.0));
        buffer.clusters = Some(clusters);
        buffer
    }

    fn commit_run_buffer(&mut self, info: &RunInfo) {
        self.ids.append(&mut self.run.0);
        self.x.extend(self.run.1.iter().map(|place| place.x));
        self.bytes
            .extend(self.run.2.iter().map(|byte| *byte as usize));
        self.width += info.advance.x;
    }

    fn commit_line(&mut self) {}
}

/// One line of body text whose digits all take the same room, so that a number that changes stands still.
#[derive(PartialEq)]
pub struct MonospacedDigits {
    pub text: String,
}

impl Component for MonospacedDigits {
    fn render(&self) -> impl IntoElement {
        let revision = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0)));
        revision.set(revision.get() + 1);
        let ink = Palette::current().secondary_label;
        let font = Face::Sans.font(13.0, &[(b"opsz", 17.0)]);
        let line = Glyphs::with_monospaced_digits(&self.text, &font);
        rect()
            .width(Size::px(line.width))
            .height(Size::px(16.0))
            .child(Canvas::new(
                revision.get(),
                move |context: &mut CanvasContext| {
                    let mut paint =
                        Paint::new(skia_safe::Color4f::new(ink.r, ink.g, ink.b, ink.a), None);
                    paint.set_anti_alias(true);
                    line.draw(context.canvas, Point::new(0.0, 12.5), &font, &paint);
                },
            ))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// The widths are Core Text's.
    #[test]
    fn lines_are_as_wide_as_core_text_makes_them() {
        let serif = |size, weight| Face::Serif.font(size, &[(b"opsz", size), (b"wght", weight)]);
        let italic = Face::SerifItalic.font(22.0, &[(b"opsz", 22.0)]);
        for (text, font, width) in [
            ("The City Keeps Its Own Moons", serif(76.0, 810.0), 1118.703),
            (
                "office fish floor affluent stiff",
                serif(15.5, 400.0),
                202.810,
            ),
            (
                "Nobody decided what colour the night should be. It was added up, one lamp at a time.",
                italic,
                779.468,
            ),
        ] {
            let line = Glyphs::new(text, &font);
            assert!((line.width - width).abs() < 0.1, "{text}: {}", line.width);
        }
        let font = Face::Sans.font(13.0, &[(b"opsz", 17.0)]);
        let line = Glyphs::with_monospaced_digits("38 lines in 0.04 ms", &font);
        assert!((line.width - 115.21).abs() < 0.1, "{}", line.width);
    }
}

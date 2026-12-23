//! SwiftUI's `Text` on a canvas: lines that wrap, in the system's face with its optical size, width and tracking.

use ctdesign::{SYSTEM_SIZE_ASCENT, SYSTEM_SIZE_DESCENT, SYSTEM_SIZE_LEADING};
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::font_style::{Slant, Weight, Width};
use skia_safe::textlayout::{
    FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextStyle, TypefaceFontProvider,
};
use skia_safe::{
    Canvas, Color4f, Font, FontArguments, FontMgr, FontStyle, FourByteTag, GlyphId, Point, Typeface,
};

use super::picture::solid;

/// How a text looks: `Font.system(size:weight:)` and its modifiers.
#[derive(Clone, Copy)]
pub struct TextLook {
    pub size: f32,
    /// 400 is regular, 900 black.
    pub weight: i32,
    /// `.width(.expanded)`.
    pub is_expanded: bool,
    /// `.monospacedDigit()`.
    pub has_even_digits: bool,
    pub tracking: f32,
    pub color: Color4f,
}

/// A laid out text. Sizes are in points.
pub struct TextBlock {
    paragraph: Paragraph,
    tracking: f32,
    ascent: f32,
    pub width: f32,
    pub height: f32,
}

impl TextLook {
    pub fn new(size: f32, weight: i32, color: Color4f) -> Self {
        Self {
            size,
            weight,
            is_expanded: false,
            has_even_digits: false,
            tracking: 0.0,
            color,
        }
    }

    /// `None` only on a system without fonts.
    pub fn block(&self, text: &str, max_width: f32) -> Option<TextBlock> {
        let (face, is_system) = self.face()?;
        let tracking = self.tracking + if is_system { tracking(self.size) } else { 0.0 };
        let ascent = (self.size * SYSTEM_SIZE_ASCENT).round();
        let leading = f32::from(u8::from(SYSTEM_SIZE_LEADING.contains(&self.size.round())));
        let line = ascent + (self.size * SYSTEM_SIZE_DESCENT).round() + leading;

        let mut faces = TypefaceFontProvider::new();
        let style = face.font_style();
        faces.register_typeface(face, Some("text"));
        let mut fonts = FontCollection::new();
        fonts.set_asset_font_manager(Some(faces.into()));
        fonts.set_default_font_manager(FontMgr::default(), None);
        let mut look = TextStyle::new();
        look.set_font_families(&["text"])
            .set_font_style(style)
            .set_font_size(self.size)
            .set_letter_spacing(tracking)
            .set_height(line / self.size)
            .set_height_override(true)
            .set_foreground_paint(&solid(self.color));
        if self.has_even_digits {
            look.add_font_feature("tnum", 1);
        }
        let mut builder = ParagraphBuilder::new(&ParagraphStyle::new(), fonts);
        builder.push_style(&look).add_text(text);
        let mut paragraph = builder.build();
        // Skia may break a line that fits exactly.
        paragraph.layout(max_width + 0.1);
        Some(TextBlock {
            tracking,
            ascent,
            width: paragraph.longest_line().ceil(),
            height: line * paragraph.line_number() as f32,
            paragraph,
        })
    }

    /// The face, and whether it is Apple's.
    fn face(&self) -> Option<(Typeface, bool)> {
        let width = match self.is_expanded {
            true => Width::EXPANDED,
            false => Width::NORMAL,
        };
        let style = |width| FontStyle::new(Weight::from(self.weight), width, Slant::Upright);
        let system = FontMgr::default();
        let Some(face) = system.match_family_style(".AppleSystemUIFont", style(Width::NORMAL))
        else {
            let face = (system.match_family_style("sans-serif", style(width)))
                .or_else(|| system.legacy_make_typeface(None, style(width)))?;
            return Some((face, false));
        };
        // Skia keeps the face at one optical size and has no expanded one by name.
        let axis = |[a, b, c, d]: [char; 4], value| Coordinate {
            axis: FourByteTag::from_chars(a, b, c, d),
            value,
        };
        let place = [
            axis(['o', 'p', 's', 'z'], self.size.clamp(17.0, 96.0)),
            axis(
                ['w', 'd', 't', 'h'],
                if self.is_expanded { 132.0 } else { 100.0 },
            ),
        ];
        let arguments = FontArguments::new().set_variation_design_position(VariationPosition {
            coordinates: &place,
        });
        let face = face.clone_with_arguments(&arguments).unwrap_or(face);
        Some((face, true))
    }
}

/// One letter of a [`TextBlock`] and its place from the block's top left corner.
pub struct Letter {
    pub font: Font,
    pub glyph: GlyphId,
    pub at: Point,
}

impl TextBlock {
    /// The letters in reading order, to draw each on its own.
    pub fn letters(&mut self) -> Vec<Letter> {
        let top = self.ascent - self.paragraph.alphabetic_baseline();
        let mut letters = Vec::new();
        let left = -self.tracking / 2.0;
        self.paragraph.visit(|_, run| {
            let Some(run) = run else { return };
            let origin = run.origin() + Point::new(left, top);
            letters.extend(
                (run.glyphs().iter().zip(run.positions())).map(|(glyph, at)| Letter {
                    font: run.font().clone(),
                    glyph: *glyph,
                    at: origin + *at,
                }),
            );
        });
        letters
    }

    pub fn draw(&self, canvas: &Canvas, at: impl Into<Point>) {
        let at = at.into();
        // Skia puts half of the tracking before a letter, SwiftUI all of it behind.
        let place = Point::new(
            at.x - self.tracking / 2.0,
            at.y + self.ascent - self.paragraph.alphabetic_baseline(),
        );
        self.paragraph.paint(canvas, place);
    }
}

/// What the system adds between the letters of its own face at `size` (the table in Apple's Human Interface
/// Guidelines).
fn tracking(size: f32) -> f32 {
    const TABLE: [(f32, f32); 17] = [
        (10.0, 0.12),
        (12.0, 0.0),
        (13.0, -0.08),
        (14.0, -0.15),
        (15.0, -0.23),
        (16.0, -0.31),
        (17.0, -0.43),
        (20.0, -0.45),
        (21.0, -0.36),
        (22.0, -0.26),
        (23.0, -0.10),
        (24.0, 0.07),
        (28.0, 0.38),
        (32.0, 0.41),
        (40.0, 0.37),
        (56.0, 0.30),
        (80.0, 0.0),
    ];
    let above = TABLE.partition_point(|(at, _)| *at < size);
    if above == 0 || above == TABLE.len() {
        return if above == 0 { TABLE[0].1 } else { 0.0 };
    }
    let ((low, from), (high, to)) = (TABLE[above - 1], TABLE[above]);
    from + (to - from) * (size - low) / (high - low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_wraps_and_is_as_tall_as_its_lines() {
        let look = TextLook::new(15.0, 400, solid_black());
        let text = "Morning! Did the tent dry out?";
        let wide = look.block(text, 1000.0).unwrap();
        let narrow = look.block(text, 120.0).unwrap();
        assert_eq!(wide.height, 19.0);
        assert!(narrow.height >= 38.0 && narrow.width <= 121.0);
        // Exactly as wide as it needs: still one line.
        assert_eq!(look.block(text, wide.width).unwrap().height, 19.0);
    }

    #[test]
    fn tracking_is_read_between_the_rows() {
        assert_eq!(tracking(15.0), -0.23);
        assert!((tracking(15.5) + 0.27).abs() < 1e-6);
        assert_eq!((tracking(4.0), tracking(146.0)), (0.12, 0.0));
    }

    fn solid_black() -> Color4f {
        Color4f::new(0.0, 0.0, 0.0, 1.0)
    }
}

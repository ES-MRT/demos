//! System symbols by name: SF Symbols on macOS, as the Swift demo shows them, and the kit's nearest glyph elsewhere.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use bk::canvas::{Canvas, CanvasContext};
use bk::prelude::*;
use bk::theme::color;
use skia_safe::{
    AlphaType, ColorType, Data, FilterMode, Image as SkImage, ImageInfo, MipmapMode, Paint,
    SamplingOptions, images,
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos::{is_dark, rasterize};

#[cfg(not(target_os = "macos"))]
fn rasterize(_: &str, _: f32, _: SymbolWeight, _: ImageScale, _: f32) -> Option<Mask> {
    None
}

#[cfg(not(target_os = "macos"))]
fn is_dark() -> bool {
    false
}

/// The coverage of a symbol, a byte a pixel, and how far down its cap-height box is from the middle of its frame.
struct Mask {
    width: usize,
    height: usize,
    drop: f32,
    alpha: Vec<u8>,
}

/// A symbol ready to draw: its picture, only alpha, and its frame in points.
#[derive(Clone)]
pub struct Drawn {
    pub image: SkImage,
    pub width: f32,
    pub height: f32,
    pub drop: f32,
}

type Key = (&'static str, u32, SymbolWeight, ImageScale, u32, bool);

thread_local! {
    static DRAWN: RefCell<HashMap<Key, Option<Drawn>>> = RefCell::default();
}

/// `name` at `points` for a screen of `backing` pixels a point; `None` where the system has no such symbol.
pub fn drawn(
    name: &'static str,
    points: f32,
    weight: SymbolWeight,
    scale: ImageScale,
    backing: f32,
) -> Option<Drawn> {
    let key = (
        name,
        points.to_bits(),
        weight,
        scale,
        backing.to_bits(),
        name.ends_with(".inverse") && is_dark(),
    );
    if let Some(drawn) = DRAWN.with_borrow(|drawn| drawn.get(&key).cloned()) {
        return drawn;
    }
    let drawn = rasterize(name, points, weight, scale, backing).and_then(|mask| {
        let size = (mask.width as i32, mask.height as i32);
        let info = ImageInfo::new(size, ColorType::Alpha8, AlphaType::Premul, None);
        let image = images::raster_from_data(&info, Data::new_copy(&mask.alpha), mask.width)?;
        Some(Drawn {
            image,
            width: mask.width as f32 / backing,
            height: mask.height as f32 / backing,
            drop: mask.drop,
        })
    });
    DRAWN.with_borrow_mut(|all| all.insert(key, drawn.clone()));
    drawn
}

/// SwiftUI's `Image(systemName:)` with its `.font`, `.fontWeight`, `.imageScale` and `.foregroundStyle`.
#[derive(Clone, PartialEq)]
pub struct SystemImage {
    name: &'static str,
    points: f32,
    weight: SymbolWeight,
    scale: ImageScale,
    color: Option<Rgba>,
    is_centered: bool,
}

impl SystemImage {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            points: 13.0,
            weight: SymbolWeight::Regular,
            scale: ImageScale::Medium,
            color: None,
            is_centered: false,
        }
    }

    pub fn font(mut self, points: f32) -> Self {
        self.points = points;
        self
    }

    pub fn font_weight(mut self, weight: SymbolWeight) -> Self {
        self.weight = weight;
        self
    }

    pub fn image_scale(mut self, scale: ImageScale) -> Self {
        self.scale = scale;
        self
    }

    /// The label's colour unless set.
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Centres the capitals' height instead of the symbol's frame, as a control or a list row does.
    pub fn centered(mut self) -> Self {
        self.is_centered = true;
        self
    }
}

impl Component for SystemImage {
    fn render(&self) -> impl IntoElement {
        let backing = *Platform::get().current_window().scale_factor.read() as f32;
        let tint = self.color.unwrap_or_else(|| Palette::current().label);
        let Some(drawn) = drawn(self.name, self.points, self.weight, self.scale, backing) else {
            return Image::system(nearest(self.name))
                .size(self.points * 1.25)
                .font_weight(self.weight)
                .color(tint)
                .into_element();
        };
        let mut hasher = DefaultHasher::new();
        (self.name, self.points.to_bits(), self.weight, self.scale).hash(&mut hasher);
        [tint.r, tint.g, tint.b, tint.a, backing]
            .map(f32::to_bits)
            .hash(&mut hasher);
        let (width, height, drop) = (drawn.width, drawn.height, drawn.drop);
        rect()
            .width(Size::px(width))
            .height(Size::px(height))
            .maybe(self.is_centered, |view| view.offset_y(drop))
            .child(Canvas::new(
                hasher.finish(),
                move |context: &mut CanvasContext| {
                    let mut paint = Paint::default();
                    paint.set_color(color(tint));
                    context.canvas.draw_image_rect_with_sampling_options(
                        &drawn.image,
                        None,
                        skia_safe::Rect::from_wh(width, height),
                        SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
                        &paint,
                    );
                },
            ))
            .into_element()
    }
}

/// The kit's own glyph for a system without SF Symbols.
// shortcut: many names share a glyph that only comes close, draw their own when the app ships on Linux
fn nearest(name: &str) -> Symbol {
    match name {
        "hand.wave" => Symbol::FaceSmiling,
        "sidebar.left" | "sidebar.right" | "sidebar.leading" => Symbol::SidebarLeft,
        "rectangle.topthird.inset.filled" => Symbol::MacWindow,
        "macwindow.on.rectangle" | "macwindow.badge.plus" => Symbol::MacWindowOnRectangle,
        "rectangle.bottomhalf.inset.filled" => Symbol::MenubarDockRectangle,
        "rectangle.split.3x1" => Symbol::RectangleSplit3x1,
        "list.bullet" | "list.bullet.rectangle" => Symbol::ListBullet,
        "switch.2" => Symbol::Switch2,
        "button.horizontal" => Symbol::CapsuleOnRectangle,
        "flag" => Symbol::Flag,
        "progress.indicator" | "clock.arrow.circlepath" => Symbol::Timer,
        "person.crop.circle" | "person.fill" => Symbol::PersonCropCircle,
        "exclamationmark.bubble" | "ladybug" => Symbol::ExclamationMarkCircle,
        "info.circle" | "questionmark.circle" => Symbol::InfoCircle,
        "arrow.right.and.line.vertical.and.arrow.left" => Symbol::Contract,
        "text.word.spacing" => Symbol::TextJustify,
        "text.justify.left" | "doc.text" => Symbol::TextAlignLeft,
        "textformat.size" | "textformat" => Symbol::TextFormatSize,
        "rectangle.3.group" | "square.grid.2x2" => Symbol::SquareGrid,
        "square.grid.3x3.fill" => Symbol::SquareGrid3x3,
        "paintpalette" | "circle.lefthalf.filled" => Symbol::CircleHalf,
        "airplane.departure" => Symbol::PaperPlane,
        "globe" | "circle.dotted.circle" => Symbol::Network,
        "folder" => Symbol::Folder,
        "trash" => Symbol::Trash,
        "xmark" => Symbol::XMark,
        "plus" => Symbol::Plus,
        "checkmark" => Symbol::Checkmark,
        "magnifyingglass" => Symbol::MagnifyingGlass,
        "ellipsis" => Symbol::Ellipsis,
        "shuffle" => Symbol::Shuffle,
        "play.fill" => Symbol::Play,
        "pause.fill" => Symbol::Pause,
        "backward.end.fill" => Symbol::Backward,
        "forward.end.fill" | "forward.end" => Symbol::Forward,
        "chevron.right" | "chevron.forward" => Symbol::ChevronRight,
        "chevron.left" | "chevron.backward" => Symbol::ChevronLeft,
        "chevron.up.chevron.down" => Symbol::ChevronUpDown,
        "book" | "book.pages" => Symbol::Bookmark,
        _ => Symbol::Circle,
    }
}

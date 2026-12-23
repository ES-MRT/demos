use std::cell::OnceCell;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::path::Path;

use bk::adornments::initials;
use bk::canvas::{Canvas as CanvasView, CanvasContext};
use bk::menu::truncate_middle;
use bk::platform::WindowControls;
use bk::prelude::*;
use bk::views::toast::use_toasts;
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::gradient::{Colors, Gradient, Interpolation};
use skia_safe::{
    Canvas, Color, Color4f, Data, EncodedImageFormat, FilterMode, FontArguments, FontMgr,
    FontStyle, FourByteTag, Image as SkImage, MipmapMode, Paint, Path as SkPath, Point, Rect,
    SamplingOptions, TileMode, Typeface, shaders, surfaces,
};

use crate::controls::{BorderlessButton, control_row, form_field, labeled};
use crate::layout::{FormPage, PageNote};
use crate::page::Page;
use crate::symbols::{self, SystemImage};

const FIRST: [&str; 22] = [
    "Ada", "Bruno", "Carla", "Dario", "Elena", "Felix", "Greta", "Hugo", "Ines", "Jonas", "Kira",
    "Leo", "Mara", "Nils", "Olga", "Pablo", "Quinn", "Rosa", "Stefan", "Tara", "Uma", "Viktor",
];
const LAST: [&str; 15] = [
    "Almeida", "Berg", "Castillo", "Dahl", "Eriksen", "Fontaine", "Garcia", "Hoffmann", "Ivanov",
    "Jensen", "Keller", "Lindgren", "Moreau", "Novak", "Okafor",
];

fn random_name() -> String {
    let pick = RandomState::new().hash_one(0) as usize;
    let (first, last) = (pick % FIRST.len(), pick / FIRST.len() % LAST.len());
    format!("{} {}", FIRST[first], LAST[last])
}

#[derive(PartialEq)]
pub struct AvatarPage;

impl Component for AvatarPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let name = use_state(random_name);
        let shows_initials = use_state(|| true);
        let mut picture = use_state(|| None::<SkImage>);
        let mut file_name = use_state(|| None::<String>);
        let size = use_state(|| 128.0f64);
        let contacts = use_hook(|| (0..30).map(|_| random_name()).collect::<Vec<_>>());
        let avatar = Avatar {
            name: name.read().clone(),
            shows_initials: *shows_initials.read(),
            picture: picture.read().clone(),
            size: *size.read() as f32,
        };
        let header = VStack::new()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(8.0)
            .padding((22.0, 0.0))
            .child(rect().padding((0.0, 0.0, 12.0, 0.0)).child(avatar.clone()))
            .child(Text::new(Page::Avatar.title()).font(LARGE_TITLE).bold(true))
            .child(
                Text::new(Page::Avatar.summary())
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
            );

        let mut open = move |path: &Path| {
            file_name.set(
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned()),
            );
            let decoded = std::fs::read(path)
                .ok()
                .and_then(|bytes| SkImage::from_encoded(Data::new_copy(&bytes)));
            if decoded.is_none() {
                toasts.show("This file is not a picture");
            }
            picture.set(decoded);
        };
        let choose = move |_| {
            spawn(async move {
                let dialog = FileDialog::open().title("Select an Avatar");
                if let Some(path) = dialog.present(&WindowControls::get()).await.first() {
                    open(path);
                }
            });
        };
        let shown = file_name.read().clone().unwrap_or_else(|| "None".into());
        // SwiftUI cuts the name where the row ends.
        let label = truncate_middle(&shown, 380.0, |text| text.chars().count() as f32 * 7.0);
        let file = HStack::new()
            .spacing(10.0)
            .cross_align(Alignment::Center)
            .child(
                Button::new("Choose Picture")
                    .label(move || {
                        HStack::new()
                            .spacing(11.0)
                            .cross_align(Alignment::Center)
                            .child(SystemImage::new("folder"))
                            .child(Text::new(label.clone()).line_limit(1))
                    })
                    .accessibility_value(shown)
                    .on_press(choose),
            )
            .child(
                BorderlessButton::new("Remove Picture", "trash", move |()| {
                    picture.set(None);
                    file_name.set(None);
                })
                .disabled(file_name.read().is_none()),
            );

        let export = BorderlessButton::new("Export to File", "square.and.arrow.down", move |()| {
            let scale = *Platform::get().current_window().scale_factor.peek() as f32;
            let Some(png) = avatar.png(scale) else {
                toasts.show("The avatar could not be drawn");
                return;
            };
            spawn(async move {
                let dialog = FileDialog::save("Avatar.png")
                    .title("Save the Avatar")
                    .allowed_content_types(vec![ContentType::extension("png")]);
                let chosen = dialog.present(&WindowControls::get()).await;
                let Some(path) = chosen.first() else { return };
                toasts.show(match std::fs::write(path, png.as_bytes()) {
                    Ok(()) => {
                        let name = path.file_name().unwrap_or_default().to_string_lossy();
                        format!("Saved as {name}")
                    }
                    Err(error) => error.to_string(),
                });
            });
        });

        let settings = Section::new().children([
            labeled(
                "Text",
                form_field(name, "Text").autocorrection_disabled(true),
                None,
            ),
            labeled(
                "Show Initials",
                rect(),
                Some(
                    Switch::new("Show Initials", shows_initials)
                        .size(ControlSize::Mini)
                        .into_element(),
                ),
            ),
            control_row("File", file),
            control_row(
                "Size",
                NumberField::new("Size", size)
                    .range(24.0..=320.0)
                    .step(8.0)
                    .page_step(8.0),
            ),
            labeled("Export to File", rect(), Some(export.into_element())),
        ]);
        let contacts = Section::titled("Contacts").children(contacts.iter().map(|name| {
            HStack::new()
                .width(Size::fill())
                .main_align(Alignment::Start)
                .cross_align(Alignment::Center)
                .spacing(12.0)
                .padding((4.0, 0.0))
                .child(Avatar {
                    name: name.clone(),
                    shows_initials: true,
                    picture: None,
                    size: 40.0,
                })
                .child(Text::new(name.clone()))
                .into_element()
        }));
        let note = Section::titled("Made With").children([PageNote {
            elements: "initials, AvatarStyle::gradient_of, Canvas, FileDialog",
            note: Some(
                "This one is drawn with Canvas, in the rounded face and so that it can be exported; the kit’s Avatar gives the initials and the colour of a name, so a name always gets the same one.",
            ),
        }
        .into_element()]);
        FormPage(
            Form::new()
                .section(Section::new().illustration(header))
                .section(settings)
                .section(contacts)
                .section(note),
        )
    }
}

/// A circle with a picture, the initials of a name, or a person.
#[derive(Clone)]
pub struct Avatar {
    pub name: String,
    pub shows_initials: bool,
    pub picture: Option<SkImage>,
    pub size: f32,
}

impl PartialEq for Avatar {
    fn eq(&self, other: &Self) -> bool {
        let picture = |avatar: &Self| avatar.picture.as_ref().map(SkImage::unique_id);
        self.name == other.name
            && self.shows_initials == other.shows_initials
            && self.size == other.size
            && picture(self) == picture(other)
    }
}

impl Component for Avatar {
    fn render(&self) -> impl IntoElement {
        let backing = *Platform::get().current_window().scale_factor.read() as f32;
        let gradient = AvatarStyle::gradient_of(&self.name);
        let mut hasher = DefaultHasher::new();
        (&self.name, self.shows_initials).hash(&mut hasher);
        (self.size.to_bits(), backing.to_bits()).hash(&mut hasher);
        gradient.map(Rgba::to_rgba8).hash(&mut hasher);
        self.picture
            .as_ref()
            .map(SkImage::unique_id)
            .hash(&mut hasher);
        let avatar = self.clone();
        rect()
            .width(Size::px(self.size))
            .height(Size::px(self.size))
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt(if self.name.is_empty() {
                "Avatar".into()
            } else {
                format!("Avatar of {}", self.name)
            })
            .child(CanvasView::new(
                hasher.finish(),
                move |context: &mut CanvasContext| avatar.draw(context.canvas, backing, gradient),
            ))
    }
}

impl Avatar {
    fn draw(&self, canvas: &Canvas, backing: f32, gradient: [Rgba; 2]) {
        let size = self.size;
        let bounds = Rect::from_wh(size, size);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        if let Some(picture) = &self.picture {
            let (width, height) = (picture.width() as f32, picture.height() as f32);
            let side = width.min(height);
            let middle = Rect::from_xywh((width - side) / 2.0, (height - side) / 2.0, side, side);
            canvas.save();
            canvas.clip_path(&SkPath::oval(bounds, None), None, true);
            canvas.draw_image_rect_with_sampling_options(
                picture,
                Some((&middle, skia_safe::canvas::SrcRectConstraint::Fast)),
                bounds,
                SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
                &paint,
            );
            canvas.restore();
            return;
        }
        let stops = gradient.map(|ink| Color4f::new(ink.r, ink.g, ink.b, ink.a));
        let stops = Colors::new_evenly_spaced(&stops, TileMode::Clamp, None);
        paint.set_shader(shaders::linear_gradient(
            (Point::new(0.0, 0.0), Point::new(0.0, size)),
            &Gradient::new(stops, Interpolation::default()),
            None,
        ));
        canvas.draw_oval(bounds, &paint);

        let mut ink = Paint::default();
        ink.set_anti_alias(true).set_color(Color::WHITE);
        let points = size * 0.4;
        let initials = if self.shows_initials {
            initials(&self.name)
        } else {
            String::new()
        };
        if !initials.is_empty() {
            let Some(typeface) = rounded_typeface(&initials) else {
                return;
            };
            let mut font = skia_safe::Font::new(typeface, points);
            font.set_subpixel(true);
            let (width, _) = font.measure_str(&initials, None);
            let (_, metrics) = font.metrics();
            let baseline = (size - metrics.ascent - metrics.descent) / 2.0;
            canvas.draw_str(&initials, ((size - width) / 2.0, baseline), &font, &ink);
            return;
        }
        let weight = SymbolWeight::Semibold;
        match symbols::drawn("person.fill", points, weight, ImageScale::Medium, backing) {
            Some(person) => {
                let (width, height) = (person.width, person.height);
                let place =
                    Rect::from_xywh((size - width) / 2.0, (size - height) / 2.0, width, height);
                canvas.draw_image_rect_with_sampling_options(
                    &person.image,
                    None,
                    place,
                    SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
                    &ink,
                );
            }
            None => {
                canvas.draw_circle((size * 0.5, size * 0.4), size * 0.1, &ink);
                let shoulders = Rect::from_xywh(size * 0.32, size * 0.53, size * 0.36, size * 0.34);
                canvas.draw_arc(shoulders, 180.0, 180.0, true, &ink);
            }
        }
    }

    fn png(&self, scale: f32) -> Option<Data> {
        let side = (self.size * scale).round() as i32;
        let mut surface = surfaces::raster_n32_premul((side, side))?;
        surface.canvas().scale((scale, scale));
        self.draw(
            surface.canvas(),
            scale,
            AvatarStyle::gradient_of(&self.name),
        );
        surface
            .image_snapshot()
            .encode(None, EncodedImageFormat::PNG, None)
    }
}

/// SF Pro Rounded where the system has it, else a semibold sans that can write `text`.
fn rounded_typeface(text: &str) -> Option<Typeface> {
    thread_local!(static ROUNDED: OnceCell<Option<Typeface>> = const { OnceCell::new() });
    const SEMIBOLD: f32 = 600.0;
    let rounded = ROUNDED.with(|rounded| {
        rounded
            .get_or_init(|| {
                let bytes = std::fs::read("/System/Library/Fonts/SFNSRounded.ttf").ok()?;
                let face = FontMgr::default().new_from_data(Data::new_copy(&bytes), None)?;
                let weight = [Coordinate {
                    axis: FourByteTag::from_chars('w', 'g', 'h', 't'),
                    value: SEMIBOLD,
                }];
                face.clone_with_arguments(&FontArguments::new().set_variation_design_position(
                    VariationPosition {
                        coordinates: &weight,
                    },
                ))
            })
            .clone()
    });
    let first = text.chars().next()? as i32;
    rounded
        .filter(|face| face.unichar_to_glyph(first) != 0)
        .or_else(|| {
            let style = FontStyle::new(
                600.into(),
                skia_safe::font_style::Width::NORMAL,
                skia_safe::font_style::Slant::Upright,
            );
            FontMgr::default().match_family_style_character("", style, &[], first)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_export_is_a_round_png_at_the_screens_scale() {
        let avatar = Avatar {
            name: "Ada Berg".into(),
            shows_initials: true,
            picture: None,
            size: 24.0,
        };
        let mut surface = surfaces::raster_n32_premul((48, 48)).expect("a surface");
        surface.canvas().scale((2.0, 2.0));
        avatar.draw(surface.canvas(), 2.0, [Rgba::rgb8(0, 0, 0); 2]);
        let pixels = surface.image_snapshot();
        let pixels = pixels.peek_pixels().expect("raster pixels");
        assert_eq!(pixels.get_color((0, 0)).a(), 0);
        assert_eq!(pixels.get_color((24, 3)).a(), 255);
    }
}

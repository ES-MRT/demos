//! Shaders of several passes over Skia: programs in SkSL, textures that hold a simulation, and a view that draws a
//! scene every frame. It is the counterpart of the Swift demo's `MetalStage`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use bk::canvas::{Canvas, CanvasContext};
use bk::prelude::*;
use skia_safe::runtime_effect::ChildPtr;
use skia_safe::{
    AlphaType, BlendMode, Canvas as SkCanvas, ColorType, Data, FilterMode, Image as SkImage,
    ImageInfo, Matrix, MipmapMode, Paint, RuntimeEffect, SamplingOptions, Shader, Surface,
    TileMode,
};

/// A compiled SkSL shader. Its `main` takes the position in the space it is drawn in: points on the stage, pixels in a
/// [`Texture`].
pub struct Program(RuntimeEffect);

impl Program {
    /// Compiles `source`; the error is the compiler's own text.
    pub fn new(source: &str) -> Result<Self, String> {
        RuntimeEffect::make_for_shader(source, None).map(Self)
    }

    /// The program with its uniforms by name and its `uniform shader`s in the order it declares them. `None`, with a
    /// line on the standard error, when a uniform is missing, unknown or of another size.
    pub fn shader(&self, uniforms: &[(&str, &[f32])], children: &[Shader]) -> Option<Shader> {
        let mut bytes = vec![0; self.0.uniform_size()];
        let slots = self.0.uniforms();
        let bound = slots.iter().all(|slot| {
            let value = uniforms.iter().find(|(name, _)| *name == slot.name());
            match value {
                Some((_, values)) if values.len() * 4 == slot.size_in_bytes() => {
                    let place = bytes[slot.offset()..].chunks_exact_mut(4);
                    for (place, value) in place.zip(*values) {
                        place.copy_from_slice(&value.to_ne_bytes());
                    }
                    true
                }
                _ => {
                    eprintln!(
                        "the uniform `{}` is missing or of another size",
                        slot.name()
                    );
                    false
                }
            }
        });
        if !bound || uniforms.len() != slots.len() || children.len() != self.0.children().len() {
            eprintln!("a shader takes {} uniforms", slots.len());
            return None;
        }
        let children: Vec<ChildPtr> = children.iter().cloned().map(ChildPtr::from).collect();
        self.0.make_shader(Data::new_copy(&bytes), &children, None)
    }
}

/// A picture a pass writes and the next one reads: two surfaces that swap, on the GPU when the canvas is.
pub struct Texture {
    front: Surface,
    back: Surface,
    pub width: i32,
    pub height: i32,
}

impl Texture {
    /// `RGBAF16` holds any number, `RGBA8888` holds 0 to 1. Both start at zero.
    pub fn new(canvas: &SkCanvas, width: i32, height: i32, format: ColorType) -> Option<Self> {
        let (width, height) = (width.max(1), height.max(1));
        let info = ImageInfo::new((width, height), format, AlphaType::Premul, None);
        let surface = || {
            let mut surface = canvas.new_surface(&info, None)?;
            surface.canvas().clear(skia_safe::Color::TRANSPARENT);
            Some(surface)
        };
        Some(Self {
            front: surface()?,
            back: surface()?,
            width,
            height,
        })
    }

    /// Runs `shader` for every pixel. It may read this same texture: it sees what was there before.
    pub fn pass(&mut self, shader: Option<Shader>) {
        let Some(shader) = shader else { return };
        let mut paint = Paint::default();
        paint.set_shader(shader).set_blend_mode(BlendMode::Src);
        self.back.canvas().draw_paint(&paint);
        std::mem::swap(&mut self.front, &mut self.back);
    }

    /// Draws over what is there, in pixels.
    pub fn draw(&mut self, draw: impl FnOnce(&SkCanvas)) {
        draw(self.front.canvas());
    }

    pub fn image(&mut self) -> SkImage {
        self.front.image_snapshot()
    }

    /// The texture as a child of the next pass, in its own pixels, clamped at its edges and with its numbers untouched.
    pub fn sampler(&mut self, filter: FilterMode) -> Option<Shader> {
        raw_sampler(&self.image(), filter, TileMode::Clamp, None)
    }
}

/// `image` as a child of a program, without colour management. `matrix` moves it into the space it is read in.
pub fn raw_sampler(
    image: &SkImage,
    filter: FilterMode,
    tile: TileMode,
    matrix: Option<&Matrix>,
) -> Option<Shader> {
    image.to_raw_shader(
        (tile, tile),
        SamplingOptions::new(filter, MipmapMode::None),
        matrix,
    )
}

/// Something that draws itself every frame. The page keeps it in an `Rc<RefCell<_>>` and changes it directly.
pub trait Drawing: 'static {
    /// Draws one frame in points. `delta` is the time since the last one, at most 1/20 s, and 0 while paused.
    fn draw(&mut self, context: &mut CanvasContext, delta: f32);
}

/// Shows a [`Drawing`] and draws it for as long as it is on screen and not paused.
pub struct Stage<S: Drawing> {
    scene: Rc<RefCell<S>>,
    is_paused: bool,
}

impl<S: Drawing> Stage<S> {
    pub fn new(scene: Rc<RefCell<S>>) -> Self {
        Self {
            scene,
            is_paused: false,
        }
    }

    pub fn paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }
}

// Never equal: a page that renders again has changed its scene, and a paused stage shows it only by drawing.
impl<S: Drawing> PartialEq for Stage<S> {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl<S: Drawing> Component for Stage<S> {
    fn render(&self) -> impl IntoElement {
        use_animation_timeline(!self.is_paused);
        let frame = use_hook(|| Rc::new(Cell::new(0u64)));
        let last = use_hook(|| Rc::new(Cell::new(None::<Instant>)));
        frame.set(frame.get() + 1);
        let (scene, is_paused) = (self.scene.clone(), self.is_paused);
        rect().expanded().child(Canvas::new(
            frame.get(),
            move |context: &mut CanvasContext| {
                let now = Instant::now();
                let delta = last
                    .replace(Some(now))
                    .filter(|_| !is_paused)
                    .map_or(0.0, |last| (now - last).as_secs_f32().min(1.0 / 20.0));
                scene.borrow_mut().draw(context, delta);
            },
        ))
    }
}

/// A scene that lives as long as the view.
pub fn use_scene<S: Drawing>(make: impl FnOnce() -> S) -> Rc<RefCell<S>> {
    use_hook(|| Rc::new(RefCell::new(make())))
}

#[cfg(test)]
mod tests {
    use skia_safe::surfaces;

    use super::*;

    #[test]
    fn a_pass_reads_what_the_last_one_wrote() {
        let mut stage = surfaces::raster_n32_premul((4, 4)).unwrap();
        let mut texture = Texture::new(stage.canvas(), 4, 4, ColorType::RGBAF16).unwrap();
        let add = Program::new(
            "uniform shader before; uniform float amount;
             half4 main(float2 p) { return before.eval(p) + half4(amount, 0, 0, 1); }",
        )
        .unwrap();
        for _ in 0..3 {
            let before = texture.sampler(FilterMode::Nearest).unwrap();
            texture.pass(add.shader(&[("amount", &[1.5])], &[before]));
        }
        let info = ImageInfo::new((1, 1), ColorType::RGBAF32, AlphaType::Premul, None);
        let mut pixel = [0u8; 16];
        let image = texture.image();
        assert!(image.read_pixels(
            &info,
            &mut pixel,
            16,
            (2, 2),
            skia_safe::image::CachingHint::Allow
        ));
        assert_eq!(f32::from_ne_bytes(pixel[..4].try_into().unwrap()), 4.5);
    }

    #[test]
    fn a_missing_uniform_draws_nothing() {
        let program =
            Program::new("uniform float a; half4 main(float2 p) { return half4(a); }").unwrap();
        assert!(program.shader(&[], &[]).is_none());
        assert!(program.shader(&[("a", &[1.0, 2.0])], &[]).is_none());
        assert!(program.shader(&[("a", &[1.0])], &[]).is_some());
    }
}

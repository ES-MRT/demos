use bk::canvas::CanvasContext;
use bk::prelude::*;
use skia_safe::{ColorType, FilterMode, Paint};

use crate::gpu::*;
use crate::layout::{IdeaPage, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FluidInk,
    elements: "",
    steps: &[],
    sources: &[],
};

struct Test {
    step: Program,
    show: Program,
    texture: Option<Texture>,
    time: f32,
    frames: u32,
    spent: f32,
}

impl Drawing for Test {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.time += delta;
        self.frames += 1;
        self.spent += delta;
        if self.spent > 1.0 {
            eprintln!("{} fps", self.frames as f32 / self.spent);
            self.frames = 0;
            self.spent = 0.0;
        }
        let (w, h) = (640, 480);
        if self.texture.is_none() {
            self.texture = Texture::new(context.canvas, w, h, ColorType::RGBAF16);
            eprintln!("gpu {}", context.canvas.recording_context().is_some());
        }
        let Some(texture) = &mut self.texture else {
            return;
        };
        for _ in 0..40 {
            let before = texture.sampler(FilterMode::Linear);
            texture.pass(
                self.step
                    .shader(&[("time", &[self.time])], &[before.unwrap()]),
            );
        }
        let child = texture.sampler(FilterMode::Linear).unwrap();
        let mut paint = Paint::default();
        paint.set_shader(
            self.show
                .shader(&[("size", &[context.width, context.height])], &[child]),
        );
        context.canvas.draw_paint(&paint);
    }
}

#[derive(PartialEq)]
pub struct FluidInkPage;

impl Component for FluidInkPage {
    fn render(&self) -> impl IntoElement {
        let scene = use_scene(|| {
            Test {
            step: Program::new("uniform shader b; uniform float time; half4 main(float2 p) { float2 c = float2(320, 240) + 150 * float2(cos(time), sin(time * 1.3)); float d = exp(-dot(p - c, p - c) / 300); return b.eval(p + (p - c) * 0.004) * 0.999 + half4(half3(d * 0.03, d * d * 0.02, d * 0.05), 0) + half4(0, 0, 0, 0.1); }").unwrap(),
            show: Program::new("uniform shader b; uniform float2 size; half4 main(float2 p) { return half4(half3(b.eval(p / size * float2(640, 480)).rgb), 1); }").unwrap(),
            texture: None, time: 0.0, frames: 0, spent: 0.0,
        }
        });
        IdeaPage::new()
            .stage(Stage::new(scene))
            .control(Text::new("Forty passes a frame"))
    }
}

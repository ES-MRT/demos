use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::LightTable,
    elements: "MTKView, Metal compute kernels, DragGesture",
    steps: &[
        "Everything you paint is a texture: lamps have a colour, walls are solid and dark. Jump flooding turns ",
        "it into a map of distances, so a ray can leap over empty space.",
        "Near a wall, light changes from pixel to pixel but a few directions are enough. Far away it is the ",
        "other way round. Radiance cascades build on this trade.",
        "The first cascade has a probe at every cell, 4 directions and very short rays. Each next one has a ",
        "quarter of the probes, four times the directions and rays four times as long. So all six cost the same.",
        "They are merged from far to near. A ray that hits something keeps that light. A ray that passes asks ",
        "the next cascade what lies further on.",
        "Blending the four probes around a point too early draws rings around lamps. Here every ray is aimed ",
        "at each of the four in turn, and only the finished answers are blended.",
        "Walls also throw back a part of the light they received in the last frame, so light goes around ",
        "corners. Nothing is random, so there is no noise to clean up.",
    ],
    sources: &[
        Source {
            title: "Radiance Cascades for GameMaker",
            detail: "Yaazarai. Compact shaders with several cures for the rings, among them the bilinear fix.",
            url: "https://github.com/Yaazarai/GMShaders-Radiance-Cascades",
        },
        Source {
            title: "Shaders_RadianceCascades",
            detail: "SimonDev. The same idea step by step, each in its own pass.",
            url: "https://github.com/simondevyoutube/Shaders_RadianceCascades",
        },
        Source {
            title: "Building Real-Time Global Illumination",
            detail: "Jason McGhee. An article you can paint in.",
            url: "https://jason.today/rc",
        },
        Source {
            title: "Holographic Radiance Cascades",
            detail: "Freeman, Sannikov and Margel, 2025. A sharper successor for small lamps and hard shadows.",
            url: "https://arxiv.org/abs/2505.02041",
        },
    ],
};

#[derive(PartialEq)]
pub struct LightTablePage;

impl Component for LightTablePage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

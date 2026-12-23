use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::LivingGradient,
    elements: "MeshGradient, TimelineView, Canvas",
    steps: &[
        "The colours sit on a grid of 5 by 4 points. MeshGradient fills the patches between them, so moving a ",
        "point drags its colour along.",
        "Every point has a home and drifts around it on two slow waves whose lengths never line up, so the ",
        "motion does not visibly repeat.",
        "The pointer pushes or pulls the homes. The push grows with distance, then dies away in a bell curve. ",
        "Kept below a limit, that shape can never fold the mesh over itself.",
        "A spring takes each point to where it should be. The springs differ a little, so the sheet ripples ",
        "instead of moving as one.",
        "Colours are mixed in Oklab, where a step looks as large as it is. A palette change goes around the ",
        "hue circle instead of through its grey centre, and spreads out from the pointer.",
        "Grain on top hides the faint bands that eight bits leave in a slow gradient. Turn on Show Mesh to ",
        "see the points at work.",
    ],
    sources: &[
        Source {
            title: "ColorfulX",
            detail: "Lakr233. Spring-driven colour points, blended in Lab with Metal.",
            url: "https://github.com/Lakr233/ColorfulX",
        },
        Source {
            title: "MulticolorGradient",
            detail: "Arthur Guibert. The SwiftUI shader that ColorfulX grew from.",
            url: "https://github.com/ArthurGuibert/SwiftUI-MulticolorGradient",
        },
        Source {
            title: "Paper Shaders: Mesh Gradient",
            detail: "Paper. Wandering spots, a swirl and film grain.",
            url: "https://github.com/paper-design/shaders/blob/main/packages/shaders/src/shaders/mesh-gradient.ts",
        },
        Source {
            title: "A Perceptual Color Space for Image Processing",
            detail: "Björn Ottosson. The article that introduced Oklab.",
            url: "https://bottosson.github.io/posts/oklab/",
        },
    ],
};

#[derive(PartialEq)]
pub struct LivingGradientPage;

impl Component for LivingGradientPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

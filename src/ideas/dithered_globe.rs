use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::DitheredGlobe,
    elements: "MTKView, Metal fragment shaders, DragGesture",
    steps: &[
        "A shader works out how bright each point of the world is: land from layered noise, light from one sun, ",
        "the shadows that globe and ring cast on each other.",
        "Then every pixel is compared with a threshold from a small tile that repeats. Brighter becomes paper, ",
        "darker becomes ink. No greys are left.",
        "Bayer thresholds make a neat weave. Blue noise has no order and no clumps. This tile is made at launch ",
        "by always filling the emptiest spot next.",
        "Pin the pattern to the screen and turn the globe: the land slides under a fixed sieve, and every dot ",
        "boils. Lucas Pope met this in Return of the Obra Dinn.",
        "Pin it to the globe and each dot belongs to a place on the ground. The tile is wrapped around the ball ",
        "on the six sides of a cube.",
        "Near the edge the cells look too narrow for the pixels, so they double in size there. The picture has ",
        "twice the resolution of the cells, which lets them turn and keep their shape.",
    ],
    sources: &[
        Source {
            title: "Obra Dithering",
            detail: "Daniel Ilett. How to rebuild the look, and why the pattern must follow the camera.",
            url: "https://danielilett.com/2020-02-26-tut3-9-obra-dithering/",
        },
        Source {
            title: "Shader Showcase: Return of the Obra Dinn",
            detail: "Alan Zucconi. Links to Lucas Pope's own forum posts on pinning the dots to a sphere.",
            url: "https://www.alanzucconi.com/?p=10365",
        },
        Source {
            title: "Surface-Stable Fractal Dithering",
            detail: "Rune Skovbo Johansen. Dots that stay on a surface and also keep their size.",
            url: "https://github.com/runevision/Dither3D",
        },
        Source {
            title: "dithering-shader",
            detail: "Niccolò Fanton. Bayer dithering pinned to the screen, for Three.js.",
            url: "https://github.com/niccolofanton/dithering-shader",
        },
    ],
};

#[derive(PartialEq)]
pub struct DitheredGlobePage;

impl Component for DitheredGlobePage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

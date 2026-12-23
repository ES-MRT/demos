use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FoilCard,
    elements: "MTKView, Metal, ImageRenderer, Spring, onContinuousHover",
    steps: &[
        "The card is printed in layers: sky, sun, sea, border, bird and lettering. Each one is a SwiftUI view turned into a picture once, at launch.",
        "For every pixel, the graphics processor sends a line from your eye to a tilted rectangle. Where it hits gives the spot on the card, so the perspective is exact without any 3D model.",
        "A layer that lies deeper is read a little further along that same line. That small shift makes the sun sink behind the border and the bird float in front of it.",
        "Real foil has thousands of tiny grooves. Light from two neighboring grooves travels a different distance, and that difference decides which color survives. The shader adds up five such rainbows.",
        "Every finish uses that same rule. Only the direction of the grooves changes: straight, along contour lines, random for each flake, around the sun, or by shard.",
        "The pointer sets a target angle and a spring moves the card there. The light, the glare and the shadow on the wall all follow from the angle.",
    ],
    sources: &[
        Source {
            title: "ShaderKit",
            detail: "Foil effects for SwiftUI by James Rochabrun (MIT).",
            url: "https://github.com/jamesrochabrun/ShaderKit",
        },
        Source {
            title: "Holographic Foil Cards",
            detail: "Layers behind a window in Unity, by Daniel Ilett (MIT).",
            url: "https://github.com/daniel-ilett/shaders-holo-card",
        },
        Source {
            title: "Pokemon Cards CSS",
            detail: "The idea of pointer-driven gradients, by Simon Goellner.",
            url: "https://github.com/simeydotme/pokemon-cards-css",
        },
        Source {
            title: "CD-ROM Shader: Diffraction Grating",
            detail: "Why grooves make rainbows, by Alan Zucconi.",
            url: "https://www.alanzucconi.com/2017/07/15/cd-rom-shader-1/",
        },
    ],
};

#[derive(PartialEq)]
pub struct FoilCardPage;

impl Component for FoilCardPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

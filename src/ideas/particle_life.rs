use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::ParticleLife,
    elements: "MTKView, Metal compute, instanced quads, Grid of buttons",
    steps: &[
        "Every dot has one of six colours. A table says how much each colour is drawn to each other colour. The row is who feels it, the column is whom it feels it for.",
        "The table need not be fair. If red likes blue and blue flees from red, red hunts blue for ever. In real physics each push has an equal push back; here it does not, and that is where the life comes from.",
        "Each frame, every dot adds up the pulls of all dots within reach. Very close dots always push apart, so nothing falls into one point. Further out the pull grows, is strongest halfway, and fades to nothing.",
        "Friction eats half of the speed every twentieth of a second. Without it the unfair forces would heat everything up until it is only noise.",
        "The graphics processor compares each of 7,168 dots with all others, 51 million pairs a frame. One buffer is read while the other is written, so the order does not matter.",
        "A dot is a small square with a round picture on it. The glow is a second, larger and faint one: added up as light in dark mode, laid on like watercolour in light mode.",
    ],
    sources: &[
        Source {
            title: "Particle Life by Hunar Ahmad",
            detail: "The table of random rules, in a page of JavaScript and in C++.",
            url: "https://github.com/hunar4321/particle-life",
        },
        Source {
            title: "Clusters by Jeffrey Ventrella",
            detail: "The older system that inspired Particle Life.",
            url: "https://ventrella.com/Clusters/",
        },
        Source {
            title: "Particle Life Framework by Tom Mohr",
            detail: "Forces as a function of distance and rule, dots sorted into containers.",
            url: "https://github.com/tom-mohr/particle-life",
        },
        Source {
            title: "Particle Life in WebGPU by Nikita Lisitsa",
            detail: "Friction that does not depend on the frame rate, and a grid for far more dots.",
            url: "https://lisyarus.github.io/blog/posts/particle-life-simulation-in-browser-using-webgpu.html",
        },
    ],
};

#[derive(PartialEq)]
pub struct ParticleLifePage;

impl Component for ParticleLifePage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

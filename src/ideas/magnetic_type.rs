use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::MagneticType,
    elements: "Core Text variation axes, Canvas, TimelineView, TextField, Picker",
    steps: &[
        "The system font is one variable font. Weight runs from 1 to 1000 and width from 30 to 150, and every value between has its own drawing.",
        "Web pages set font-variation-settings on each letter and let the browser draw and place it again. Here each letter is read from the font once, at fifteen corners of weight and width.",
        "Those fifteen outlines have the same points in the same order. A frame only mixes the points, which is also what a variable font does inside.",
        "The distance from the pointer to a letter becomes a number from 0 to 1 along a bell curve. That number pulls a spring, so letters overshoot a little and settle.",
        "Every row must stay exactly as wide as the poster. A short search finds the width that is left for the letters far away, so they squeeze together when one swells.",
        "Push and Pull use the same bell curve to move and slant the letters. With no pointer around, a wave takes its place.",
    ],
    sources: &[
        Source {
            title: "React Bits, Variable Proximity",
            detail: "Distance to each letter, falloff curves, smoothing and an idle wave.",
            url: "https://github.com/DavidHDev/react-bits/blob/main/src/content/TextAnimations/VariableProximity/VariableProximity.jsx",
        },
        Source {
            title: "SuperHi, Reactive Type",
            detail: "A lesson that turns distance into scale and weight with one exponential.",
            url: "https://library.superhi.com/posts/how-to-make-reactive-type-as-seen-on-the-airbnb-cereal-site",
        },
        Source {
            title: "Pixelambacht, Variable Hover Effects",
            detail: "Why a changing width axis pushes the neighbours, and what to do about it.",
            url: "https://pixelambacht.nl/2017/variable-hover-effects/",
        },
    ],
};

#[derive(PartialEq)]
pub struct MagneticTypePage;

impl Component for MagneticTypePage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

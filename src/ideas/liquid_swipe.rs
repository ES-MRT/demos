use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::LiquidSwipe,
    elements: "Shape, animatableData, mask, TimelineView, DragGesture, Animation.spring",
    steps: &[
        "The next page already lies on top of this one, at full size. A mask hides all of it except a strip at the edge.",
        "The mask is one shape: a straight ledge with a bulge. A single number, the progress, sets the ledge, the height and the reach of the bulge.",
        "The bulge grows first and the ledge follows later. The liquid seems to stick to your finger before the rest gives in.",
        "SwiftUI animates that number and asks for a new outline in every frame. On release a spring takes over with the speed of your hand.",
        "Near the end the bulge swings a little past flat and back, like water that hits the far wall.",
        "Then the new page becomes the real one, and fresh waves slide in from both edges.",
    ],
    sources: &[
        Source {
            title: "Liquid Swipe by Cuberto",
            detail: "The original for iOS: a wave-shaped layer mask (MIT).",
            url: "https://github.com/Cuberto/liquid-swipe",
        },
        Source {
            title: "LiquidSwipe by Exyte",
            detail: "The same idea as a SwiftUI Shape (MIT).",
            url: "https://github.com/exyte/LiquidSwipe",
        },
        Source {
            title: "Liquid Swipe in After Effects",
            detail: "Cuberto on the design and its springs.",
            url: "https://cuberto.com/blog/liquid-swipe-animation-in-after-effects/",
        },
        Source {
            title: "Animation in React: LiquidSwipe",
            detail: "A rebuild for the web, explained step by step.",
            url: "https://lexanth.github.io/blog/liquid-swipe",
        },
    ],
};

#[derive(PartialEq)]
pub struct LiquidSwipePage;

impl Component for LiquidSwipePage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

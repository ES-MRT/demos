use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::StickerPeel,
    elements: "MTKView, Metal, ImageRenderer, Spring, DragGesture",
    steps: &[
        "Each sticker is a SwiftUI drawing turned into a picture. Copies of its silhouette, moved a few points in every direction, make the white die-cut edge.",
        "The peel is a sheet wrapped around an invisible cylinder. Ahead of the cylinder the sticker is flat. On it, the sheet bends up and over. Past half a turn it runs back, upside down.",
        "The shader works backward. For each pixel it asks which points of the sheet can end up there: up to two, one above the other. It draws the lower one first, then the white back.",
        "Where you pull sets the cylinder: its axis is at a right angle to your pull, and it rolls half as far as your hand moves, like real paper folded over.",
        "The curl's shadow is the same bent shape, moved away from the light and blurred. That one detail makes it look lifted.",
        "The pointer is tested against the picture's own transparency, so empty corners do nothing. Past a certain point the glue lets go and springs carry the sticker to your hand.",
    ],
    sources: &[
        Source {
            title: "Sticker Peel Demo",
            detail: "A flat fold with layered shadows in React, by Elisha Coad (MIT).",
            url: "https://github.com/elishacoad/sticker-peel-demo",
        },
        Source {
            title: "CapWords",
            detail: "Apple on the Design Award winner that made peeling a way to collect words.",
            url: "https://developer.apple.com/articles/capwords",
        },
        Source {
            title: "Page Curl Tutorial",
            detail: "The cylinder and its four cases, from the Solar2D community.",
            url: "https://ggcrunchy.github.io/projects/GeometryArticles/PageCurl.html",
        },
        Source {
            title: "Page Curl Forum Thread",
            detail: "Where that tutorial began.",
            url: "https://forums.solar2d.com/t/page-curl-effect-using-graphics-2-0-and-shaders/335388",
        },
    ],
};

#[derive(PartialEq)]
pub struct StickerPeelPage;

impl Component for StickerPeelPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

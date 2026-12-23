use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::Dust,
    elements: "ScrollView, ImageRenderer, MTKView, Metal point primitives",
    steps: &[
        "When you delete a message, the page draws its bubble once more into a picture, at the size and place it has on screen, and lays that picture over the list.",
        "The picture is cut into grains of one pixel, up to 250,000 of them. At rest they fit together without a seam, so nobody sees the bubble being swapped for its double.",
        "Each grain has a moment to leave. It depends mostly on how far it is from the open end, a little on smooth noise, which makes the edge ragged, and a little on luck, which sends strays ahead.",
        "In the air a grain rides the wind through a field of whirls. The field is the curl of smooth noise: it turns the dust without heaping it up. Neighbours feel almost the same air, so they move in veils and not like static.",
        "No grain remembers anything. The vertex shader works out its place from the time alone. Undo just runs the clock backwards, and the dust falls back into place as the message.",
        "The list closes the gap with an ordinary SwiftUI animation. The Metal layer lets clicks through and draws only while there is dust.",
    ],
    sources: &[
        Source {
            title: "Telegram for iOS, DustEffect",
            detail: "The original: grains in a buffer, moved by a compute shader and stirred by a small fluid simulation.",
            url: "https://github.com/TelegramMessenger/Telegram-iOS/tree/master/submodules/TelegramUI/Components/DustEffect",
        },
        Source {
            title: "Adding Particle Effects to DOM Elements with Canvas",
            detail: "CSS-Tricks: take a picture of the element, then swap it for particles.",
            url: "https://css-tricks.com/adding-particle-effects-to-dom-elements-with-canvas/",
        },
        Source {
            title: "Thanos Snap Effect Tutorial by Red Stapler",
            detail: "The same idea with a few dozen layers in place of single grains.",
            url: "https://redstapler.co/thanos-snap-effect-javascript-tutorial/",
        },
    ],
};

#[derive(PartialEq)]
pub struct DustPage;

impl Component for DustPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

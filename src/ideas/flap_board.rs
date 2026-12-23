use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::FlapBoard,
    elements: "Metal, Core Text, AVAudioEngine, TextField, Toggle",
    steps: &[
        "Every cell has a drum with 59 flaps: a blank, the letters, digits, signs and seven colours. It turns one way only, so B to A is nearly a full turn.",
        "That is why the cells finish at different times. Nobody drew that rhythm, it comes from the distances on the drum.",
        "A flap shows the upper half of one letter on its front and the lower half of the next letter on its back. Halfway down the picture changes.",
        "The falling half is one rectangle that turns around the middle line. Dividing by its depth makes the near edge wider, which gives the perspective.",
        "Light does the rest: the front darkens as it tips forward, the back flashes, and its shadow closes over the half below.",
        "All cells share one picture of the letters and take two draw calls together. The app only counts flaps and angles.",
    ],
    sources: &[
        Source {
            title: "FlipOff",
            detail: "A split-flap wall for the browser, with staggered cells and colours while they turn.",
            url: "https://github.com/magnum6actual/flipoff",
        },
        Source {
            title: "Splitflap by Yannick Loriot",
            detail: "A UIKit view with four half tiles per cell and tokens in drum order.",
            url: "https://github.com/yannickl/Splitflap",
        },
        Source {
            title: "Split-Flap Display by Scott Bezek",
            detail: "Plans and firmware for a real one, driven by stepper motors.",
            url: "https://github.com/scottbez1/splitflap",
        },
        Source {
            title: "Split-Flap Display on Wikipedia",
            detail: "Where the boards were used, and why people miss the sound.",
            url: "https://en.wikipedia.org/wiki/Split-flap_display",
        },
    ],
};

#[derive(PartialEq)]
pub struct FlapBoardPage;

impl Component for FlapBoardPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

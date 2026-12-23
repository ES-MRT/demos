use bk::prelude::*;

use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::TextFlow,
    elements: "Core Text, Canvas, TimelineView, DragGesture, accessibilityRepresentation",
    steps: &[
        "Setting text has a slow part and a fast part. The slow part turns letters into glyphs and measures them. It happens once, when the page opens.",
        "What remains is a list of positions and a list of places where a line may end. Fitting a line is a search in that list, plain arithmetic.",
        "Each line is a horizontal band. A lamp that touches the band blocks the widest slice of its circle inside it, plus some air.",
        "Blocked parts are cut out of the column. Every piece that is left and wide enough gets text, so a sentence goes on across the lamp.",
        "The spare room of a line goes between its words, up to a limit. Long words may break with a hyphen, which keeps narrow gaps even.",
        "This runs again for every frame. The lamps know nothing about text, and the text only sees circles and rectangles.",
    ],
    sources: &[
        Source {
            title: "Pretext, The Editorial Engine",
            detail: "Cheng Lou's demo page that sets text around drifting orbs in a browser.",
            url: "https://github.com/chenglou/pretext/blob/main/pages/demos/editorial-engine.ts",
        },
        Source {
            title: "Hacker News on the demo",
            detail: "Readers want to stop the motion with one click and to read to the end.",
            url: "https://news.ycombinator.com/item?id=47551254",
        },
        Source {
            title: "Pretext Demos",
            detail: "Experiments by somnai-dreams with the same library.",
            url: "https://github.com/somnai-dreams/pretext-demos",
        },
        Source {
            title: "NSTextContainer.exclusionPaths",
            detail: "The way TextKit wraps text around shapes.",
            url: "https://developer.apple.com/documentation/appkit/nstextcontainer/exclusionpaths",
        },
    ],
};

#[derive(PartialEq)]
pub struct TextFlowPage;

impl Component for TextFlowPage {
    fn render(&self) -> impl IntoElement {
        IdeaPage::new()
    }
}

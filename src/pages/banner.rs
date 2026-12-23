use bk::prelude::*;

use crate::layout::form_page;
use crate::page::Page;

#[derive(PartialEq)]
pub struct BannerPage;

impl Component for BannerPage {
    fn render(&self) -> impl IntoElement {
        let on = use_state(|| true);
        form_page(
            Page::Banner,
            "Label, Button",
            Some("A bar with a label and a button, held at the top of the page."),
            [Section::new()
                .row(Row::toggle("Show Banner", on))
                .row(Row::value("Title", "Metered connection"))],
        )
    }
}

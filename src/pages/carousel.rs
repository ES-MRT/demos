use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct CarouselPage;

impl Component for CarouselPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Carousel, "")
    }
}

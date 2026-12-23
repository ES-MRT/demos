use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct AnimationsPage;

impl Component for AnimationsPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Animations, "")
    }
}

use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct ClampPage;

impl Component for ClampPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Clamp, "")
    }
}

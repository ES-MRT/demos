use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct TabViewPage;

impl Component for TabViewPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::TabView, "")
    }
}

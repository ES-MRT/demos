use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct BoxedListsPage;

impl Component for BoxedListsPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::BoxedLists, "")
    }
}

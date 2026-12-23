use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct ToggleGroupsPage;

impl Component for ToggleGroupsPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::ToggleGroups, "")
    }
}

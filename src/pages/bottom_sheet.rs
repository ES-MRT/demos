use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct BottomSheetPage;

impl Component for BottomSheetPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::BottomSheet, "")
    }
}

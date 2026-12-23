use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct SpinnerPage;

impl Component for SpinnerPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Spinner, "")
    }
}

use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct AboutDialogPage;

impl Component for AboutDialogPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::AboutDialog, "")
    }
}

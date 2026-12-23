use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct AlertDialogPage;

impl Component for AlertDialogPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::AlertDialog, "")
    }
}

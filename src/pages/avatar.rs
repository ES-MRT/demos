use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct AvatarPage;

impl Component for AvatarPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Avatar, "")
    }
}

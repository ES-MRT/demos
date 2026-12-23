use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct MultiLayoutPage;

impl Component for MultiLayoutPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::MultiLayout, "")
    }
}

#[derive(PartialEq)]
pub struct MultiLayoutDemo;

impl Component for MultiLayoutDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

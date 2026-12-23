use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct StyleClassesPage;

impl Component for StyleClassesPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::StyleClasses, "")
    }
}

#[derive(PartialEq)]
pub struct StyleClassesDemo;

impl Component for StyleClassesDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

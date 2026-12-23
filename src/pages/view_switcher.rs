use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct ViewSwitcherPage;

impl Component for ViewSwitcherPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::ViewSwitcher, "")
    }
}

#[derive(PartialEq)]
pub struct ViewSwitcherDemo;

impl Component for ViewSwitcherDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

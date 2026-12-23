use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct NavigationViewPage;

impl Component for NavigationViewPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::NavigationView, "")
    }
}

#[derive(PartialEq)]
pub struct NavigationViewDemo;

impl Component for NavigationViewDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

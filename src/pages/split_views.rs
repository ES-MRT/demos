use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct SplitViewsPage;

impl Component for SplitViewsPage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::SplitViews, "")
    }
}

#[derive(PartialEq)]
pub struct NavigationSplitDemo;

impl Component for NavigationSplitDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

#[derive(PartialEq)]
pub struct OverlaySplitDemo;

impl Component for OverlaySplitDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded().child(Titlebar::new().title("Demo"))
    }
}

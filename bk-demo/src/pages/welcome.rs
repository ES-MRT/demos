use bk::prelude::*;

use crate::layout::StatusPage;
use crate::page::Page;

#[derive(PartialEq)]
pub struct WelcomePage;

impl Component for WelcomePage {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Welcome, "SplitView, Sidebar, SearchField").note(
            "Pick a page in the sidebar. Each one names the elements it is made of and says what BarrierKit does not have.",
        )
    }
}

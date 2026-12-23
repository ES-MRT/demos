use bk::prelude::*;

use crate::layout::{StatusPage, run_demo_button};
use crate::page::Page;
use crate::toasts::use_toasts;

#[derive(PartialEq)]
pub struct ToastsPage;

impl Component for ToastsPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        StatusPage::new(Page::Toasts, "glass_effect").child(run_demo_button("Show", move |_| {
            toasts.show("Simple Toast");
        }))
    }
}

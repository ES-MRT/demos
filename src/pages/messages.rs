use bk::prelude::*;

use crate::layout::{StatusPage, run_demo_button};
use crate::page::{DemoWindow, Page};

#[derive(PartialEq)]
pub struct MessagesPage;

impl Component for MessagesPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(Page::Messages, "use_keyframe_animator, use_phase_animator, use_content_transition, SystemFont, Canvas")
        .note("Send a text, pick an effect with the sparkles, double-click a bubble to react and click a picture to \
            open it. The people are made up: their answers are written in the app and nothing leaves the window.")
        .child(run_demo_button("Open Messages", move |()| open.open_value(DemoWindow::Messages)))
    }
}

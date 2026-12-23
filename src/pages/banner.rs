use bk::prelude::*;
use bk::views::banner::Banner;
use bk::views::toast::use_toasts;

use crate::controls::{form_field, labeled};
use crate::layout::form_page;
use crate::page::Page;
use crate::symbols::SystemImage;

#[derive(PartialEq)]
pub struct BannerPage;

impl Component for BannerPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let is_shown = use_state(|| true);
        let title = use_state(|| "Metered connection: updates are paused".to_owned());
        let button = use_state(|| "Network Settings".to_owned());
        let has_button = use_state(|| true);
        let is_prominent = use_state(|| false);
        let no_button = !*has_button.read();
        let button_row = labeled(
            "Button",
            form_field(button, "Button").disabled(no_button),
            Some(mini_switch("Show Button", has_button).into_element()),
        );
        let form = form_page(
            Page::Banner,
            "Banner, safe_area_bar",
            Some("A bar with a label and a button, held at the top of the page."),
            [Section::new().children([
                switch_row("Show Banner", is_shown, false),
                labeled("Title", form_field(title, "Title"), None),
                button_row,
                switch_row("Prominent Button", is_prominent, no_button),
            ])],
        );
        let banner = Banner::new(title.read().clone())
            .is_presented(*is_shown.read())
            .icon(SystemImage::new("info.circle"))
            .prominent(*is_prominent.read());
        let button_title = button.read().clone();
        let banner = if no_button || button_title.trim().is_empty() {
            banner
        } else {
            banner.button(button_title, move |()| toasts.show("Banner button clicked"))
        };
        rect()
            .expanded()
            .child(form)
            .safe_area_bar(VerticalEdge::Top, banner)
    }
}

fn mini_switch(title: &'static str, on: State<bool>) -> Switch {
    Switch::new(title, on).size(ControlSize::Mini)
}

fn switch_row(title: &'static str, on: State<bool>, is_disabled: bool) -> Element {
    labeled(
        title,
        rect(),
        Some(mini_switch(title, on).disabled(is_disabled).into_element()),
    )
}

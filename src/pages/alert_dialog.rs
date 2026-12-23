use bk::prelude::*;
use bk::views::feedback::Alert;
use torin::prelude::Gaps;

use crate::layout::{StatusPage, run_demo_button};
use crate::page::Page;
use crate::toasts::{Toast, toast_id, use_toasts};

#[derive(PartialEq)]
pub struct AlertDialogPage;

impl Component for AlertDialogPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let mut is_presented = use_state(|| false);
        let mut last = use_state(|| 0u64);
        let mut respond = move |response: &'static str| {
            toasts.dismiss(*last.peek());
            let id = toast_id();
            toasts.show_toast(Toast {
                id,
                title: format!("Response: {response}"),
                button: None,
            });
            last.set(id);
            is_presented.set(false);
        };
        rect()
            .expanded()
            .child(
                StatusPage::new(Page::AlertDialog, "Alert, Alert::accessory_view, ButtonRole")
                    .note("The kit places the buttons itself, side by side or stacked. Return saves, Escape cancels and Command-D discards.")
                    .child(run_demo_button("Show Alert", move |_| is_presented.set(true))),
            )
            .alert(is_presented, move || {
                // The kit's extra buttons have no role, so the first two are the accessory view and Cancel is its button.
                Alert::new(
                    "Save your changes?",
                    "The open document has changes that are not saved. If you discard them, they are lost.",
                )
                // macOS keeps an alert with three buttons narrow.
                .style(|style| AlertStyle {
                    max_width: style.width,
                    ..style
                })
                .accessory_view(Choices {
                    on_save: Callback::new(move |()| respond("save")),
                    on_discard: Callback::new(move |()| respond("discard")),
                })
                .single_button()
                .no_default_button()
                .confirm("Cancel", move |()| respond("cancel"))
                .cancel("Cancel", move |()| respond("cancel"))
            })
    }
}

#[derive(PartialEq)]
struct Choices {
    on_save: Callback<(), ()>,
    on_discard: Callback<(), ()>,
}

impl Component for Choices {
    fn render(&self) -> impl IntoElement {
        let (save, discard) = (self.on_save.clone(), self.on_discard.clone());
        let style = AlertStyle::tengen();
        VStack::new()
            .width(Size::fill())
            .spacing(style.buttons_stack_spacing)
            .margin(Gaps::new(
                0.0,
                0.0,
                style.buttons_stack_spacing - style.buttons_margin_top,
                0.0,
            ))
            .on_global_key_down(move |event: Event<KeyboardEventData>| match &event.key {
                Key::Named(NamedKey::Enter) => save.call(()),
                Key::Character(key)
                    if key.eq_ignore_ascii_case("d")
                        && event.modifiers.contains(Modifiers::META) =>
                {
                    discard.call(())
                }
                _ => {}
            })
            .child(
                Button::new("Save")
                    .style(ButtonStyle::bordered_prominent)
                    .size(ControlSize::Large)
                    .width(Size::fill())
                    .a11y_role(AccessibilityRole::DefaultButton)
                    .on_press(self.on_save.clone()),
            )
            .child(
                Button::new("Discard")
                    .role(ButtonRole::Destructive)
                    .size(ControlSize::Large)
                    .width(Size::fill())
                    .on_press(self.on_discard.clone()),
            )
    }
}

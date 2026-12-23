use std::cell::Cell;

use bk::prelude::*;

use crate::controls::{BorderlessButton, card, control_row};
use crate::layout::form_page;
use crate::page::Page;
use crate::toasts::{Toast, ToastQueue, toast_id, use_toasts};

thread_local! {
    /// The toast of the deleted items and their number. It outlives the page, because its toast stays when the page is left.
    static DELETED: Cell<(u64, u32)> = const { Cell::new((0, 0)) };
}

fn delete_one(queue: ToastQueue) {
    let (id, count) = DELETED.get();
    let is_shown = queue.contains(id);
    let (id, count) = if is_shown {
        (id, count + 1)
    } else {
        (toast_id(), 1)
    };
    DELETED.set((id, count));
    let toast = Toast {
        id,
        title: if count == 1 {
            "“Holiday Photo” deleted".into()
        } else {
            format!("{count} items deleted")
        },
        button: Some((
            "Undo",
            Callback::new(move |()| {
                let items = if count == 1 { "item" } else { "items" };
                queue.interrupt(Toast {
                    id: toast_id(),
                    title: format!("Restoring {count} {items}"),
                    button: None,
                });
            }),
        )),
    };
    if is_shown {
        queue.show_toast(toast);
    } else {
        queue.interrupt(toast);
    }
}

#[derive(PartialEq)]
pub struct ToastsPage;

impl Component for ToastsPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let dismiss = BorderlessButton::new("Dismiss This Toast", "trash", move |()| {
            toasts.dismiss(DELETED.get().0);
        })
        .disabled(!toasts.contains(DELETED.get().0));
        form_page(
            Page::Toasts,
            "glass_effect, Presence, Transition",
            Some(
                "The kit has no toast. This one is a glass capsule over the window that shows one message at a time. The pointer over it keeps it open.",
            ),
            [Section::new().illustration(card([
                control_row(
                    "Simple Toast",
                    Button::new("Show").on_press(move |_| toasts.show("This is a toast")),
                ),
                control_row(
                    "Toast With an Action",
                    HStack::new()
                        .spacing(8.0)
                        .cross_align(Alignment::Center)
                        .child(dismiss)
                        .child(Button::new("Show").on_press(move |_| delete_one(toasts))),
                ),
                control_row(
                    "Toast With a Long Title",
                    Button::new("Show").on_press(move |_| {
                        toasts.show(
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua",
                        );
                    }),
                ),
                control_row(
                    "Dismiss All Toasts",
                    Button::new("Dismiss").on_press(move |_| toasts.dismiss_all()),
                ),
            ]))],
        )
    }
}

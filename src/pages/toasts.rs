use std::cell::Cell;

use bk::prelude::*;
use bk::views::toast::{Toast, ToastQueue, use_toasts};

use crate::controls::{BorderlessButton, control_row};
use crate::layout::form_page;
use crate::page::Page;

thread_local! {
    /// The toast of the deleted items and their number. It outlives the page, because its toast stays when the page is left.
    static DELETED: Cell<(u64, u32)> = const { Cell::new((0, 0)) };
}

fn delete_one(queue: ToastQueue) {
    let (id, count) = DELETED.get();
    let is_shown = queue.contains(id);
    let count = if is_shown { count + 1 } else { 1 };
    let toast = Toast::new(if count == 1 {
        "“Holiday Photo” deleted".into()
    } else {
        format!("{count} items deleted")
    })
    .button("Undo", move |()| {
        let items = if count == 1 { "item" } else { "items" };
        queue.interrupt(format!("Restoring {count} {items}"));
    });
    if is_shown {
        DELETED.set((id, count));
        queue.show(toast.with_id(id));
    } else {
        DELETED.set((toast.id(), count));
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
            "Toasts, Toast, ToastQueue",
            Some(
                "A glass capsule over the window that shows one message at a time. The pointer over it keeps it open.",
            ),
            [Section::new().children([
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
            ])],
        )
    }
}

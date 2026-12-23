//! The kit has no toast. This shows one message at a time and queues the rest.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::platform::Timers;
use bk::prelude::*;
use torin::prelude::{Gaps, Position};

use crate::symbols::SystemImage;

#[derive(Clone, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub title: String,
    pub button: Option<(&'static str, Callback<(), ()>)>,
}

/// The toasts of a window, first the one on screen. Pages take it with [`use_toasts`].
#[derive(Clone, Copy, PartialEq)]
pub struct ToastQueue(State<Vec<Toast>>);

/// An id for a toast that is updated later.
pub fn toast_id() -> u64 {
    thread_local!(static LAST: Cell<u64> = const { Cell::new(0) });
    LAST.set(LAST.get() + 1);
    LAST.get()
}

impl ToastQueue {
    pub fn show(self, title: impl Into<String>) {
        self.show_toast(Toast {
            id: toast_id(),
            title: title.into(),
            button: None,
        });
    }

    /// Showing a toast that is already queued updates it in place.
    pub fn show_toast(mut self, toast: Toast) {
        let mut toasts = self.0.write();
        match toasts.iter_mut().find(|queued| queued.id == toast.id) {
            Some(queued) => *queued = toast,
            None => toasts.push(toast),
        }
    }

    /// Shows `toast` at once; the toast it interrupts comes back afterwards.
    pub fn interrupt(mut self, toast: Toast) {
        self.0.write().insert(0, toast);
    }

    pub fn contains(self, id: u64) -> bool {
        self.0.read().iter().any(|toast| toast.id == id)
    }

    pub fn dismiss(mut self, id: u64) {
        self.0.write().retain(|toast| toast.id != id);
    }

    pub fn dismiss_all(mut self) {
        self.0.write().clear();
    }
}

/// The queue of the [`Toasts`] around this view.
pub fn use_toasts() -> ToastQueue {
    use_consume::<ToastQueue>()
}

/// Shows toasts over `content` and hands their queue to it.
#[derive(PartialEq)]
pub struct Toasts(pub Element);

impl Component for Toasts {
    fn render(&self) -> impl IntoElement {
        let toasts = use_state(Vec::new);
        let queue = use_hook(|| {
            provide_context(ToastQueue(toasts));
            ToastQueue(toasts)
        });
        let current = toasts.read().first().cloned();
        let transition = match *use_reduced_motion().read() {
            true => Transition::OPACITY,
            false => Transition::move_edge(Edge::Bottom).combined(Transition::OPACITY),
        };
        rect().expanded().child(self.0.clone()).child(
            rect()
                .position(Position::new_absolute().bottom(20.0).left(0.0))
                .layer(Layer::Overlay)
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .child(
                    Presence::new(current.map(|toast| {
                        let id = toast.id;
                        rect().key(id).child(ToastView { toast, queue })
                    }))
                    .transition(transition),
                ),
        )
    }
}

#[derive(PartialEq)]
struct ToastView {
    toast: Toast,
    queue: ToastQueue,
}

impl Component for ToastView {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let (id, queue) = (self.toast.id, self.queue);
        // Starts again with a new title, so an updated toast gets its full time again, and stops under the pointer.
        let turn = use_hook(|| Rc::new(Cell::new(0u32)));
        let mut waited = use_state(|| None);
        let wanted = (self.toast.title.clone(), *is_hovered.read());
        if waited.peek().as_ref() != Some(&wanted) {
            turn.set(turn.get() + 1);
            if !wanted.1 {
                let (started, turn) = (turn.get(), turn.clone());
                Timers::get().after(Duration::from_secs(5), move || {
                    if turn.get() == started {
                        queue.dismiss(id);
                    }
                });
            }
            waited.set(Some(wanted));
        }
        use_drop({
            let turn = turn.clone();
            move || turn.set(0)
        });
        let button = self.toast.button.clone().map(|(title, action)| {
            Button::new(title)
                .style(|style| ButtonStyle {
                    shape: Shape::Capsule,
                    ..style
                })
                .on_press(move |_| {
                    action.call(());
                    queue.dismiss(id);
                })
        });
        HStack::new()
            .max_width(Size::px(480.0))
            .cross_align(Alignment::Center)
            .spacing(12.0)
            .padding(Gaps::new(8.0, 10.0, 8.0, 16.0))
            .a11y_role(AccessibilityRole::Status)
            .a11y_alt(self.toast.title.clone())
            .on_hover(move |hovered| is_hovered.set(hovered))
            .child(Text::new(self.toast.title.clone()).font(BODY).line_limit(2))
            .maybe_child(button)
            .child(
                Button::new("Dismiss")
                    .label(|| SystemImage::new("xmark"))
                    .style(ButtonStyle::borderless)
                    .on_press(move |_| queue.dismiss(id)),
            )
            .glass_effect(Glass::REGULAR, Shape::Capsule)
    }
}

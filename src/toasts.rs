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

/// SwiftUI's `.snappy`.
const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

impl ToastQueue {
    pub fn show(self, title: impl Into<String>) {
        self.show_toast(Toast {
            id: toast_id(),
            title: title.into(),
            button: None,
        });
    }

    /// Showing a toast that is already queued updates it in place.
    pub fn show_toast(self, toast: Toast) {
        self.change(
            |toasts| match toasts.iter_mut().find(|queued| queued.id == toast.id) {
                Some(queued) => *queued = toast,
                None => toasts.push(toast),
            },
        );
    }

    /// Shows `toast` at once; the toast it interrupts comes back afterwards.
    pub fn interrupt(self, toast: Toast) {
        self.change(|toasts| toasts.insert(0, toast));
    }

    pub fn contains(self, id: u64) -> bool {
        self.0.read().iter().any(|toast| toast.id == id)
    }

    pub fn dismiss(self, id: u64) {
        self.change(|toasts| toasts.retain(|toast| toast.id != id));
    }

    pub fn dismiss_all(self) {
        self.change(Vec::clear);
    }

    fn change(mut self, change: impl FnOnce(&mut Vec<Toast>)) {
        with_animation(SNAPPY, || change(&mut self.0.write()));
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
        // Two places by turns, so a toast that leaves and the one that replaces it move at the same time.
        let place = use_hook(|| Rc::new(Cell::new((0usize, None::<u64>))));
        let (mut taken, last) = place.get();
        if let Some(toast) = &current
            && last != Some(toast.id)
        {
            taken = 1 - taken;
            place.set((taken, Some(toast.id)));
        }
        let transition = match *use_reduced_motion().read() {
            true => Transition::OPACITY,
            false => Transition::move_edge(Edge::Bottom).combined(Transition::OPACITY),
        };
        let places = (0..2).map(|index| {
            let toast = current.clone().filter(|_| index == taken);
            rect()
                .key(index)
                .position(Position::new_absolute().bottom(20.0).left(0.0))
                .layer(Layer::Overlay)
                .width(Size::fill())
                .padding((0.0, 20.0))
                .cross_align(Alignment::Center)
                .child(
                    Presence::new(
                        toast.map(|toast| rect().key(toast.id).child(ToastView { toast, queue })),
                    )
                    .transition(transition),
                )
        });
        rect().expanded().child(self.0.clone()).children(places)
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
        let secondary = Palette::current().secondary_label;
        HStack::new()
            .max_width(Size::px(480.0))
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if event.key == Key::Named(NamedKey::Escape) {
                    queue.dismiss(id);
                }
            })
            .cross_align(Alignment::Center)
            .spacing(12.0)
            .padding(Gaps::new(8.0, 10.0, 8.0, 16.0))
            .a11y_role(AccessibilityRole::Status)
            .a11y_alt(self.toast.title.clone())
            .on_hover(move |hovered| is_hovered.set(hovered))
            .child(
                // What the paddings, the gaps, the buttons and the widest title of one leave of the 480 points.
                Text::new(self.toast.title.clone())
                    .max_width(Size::px(if button.is_some() { 340.0 } else { 418.0 }))
                    .font(BODY)
                    .font_feature(("tnum", 1))
                    .line_limit(2),
            )
            .maybe_child(button)
            .child(
                Button::new("Dismiss")
                    .label(move || SystemImage::new("xmark").color(secondary))
                    .style(ButtonStyle::borderless)
                    .style(|style| ButtonStyle {
                        padding_x: 0.0,
                        ..style
                    })
                    .width(Size::px(24.0))
                    .on_press(move |_| queue.dismiss(id)),
            )
            .glass_effect(Glass::REGULAR, Shape::Capsule)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use bk::testing::TestWindow;
    use torin::prelude::Size2D;

    use super::*;
    use crate::controls::testing::settle;

    thread_local!(static QUEUE: RefCell<Option<ToastQueue>> = const { RefCell::new(None) });

    #[derive(PartialEq)]
    struct Page;

    impl Component for Page {
        fn render(&self) -> impl IntoElement {
            QUEUE.set(Some(use_toasts()));
            rect()
        }
    }

    fn titles(window: &TestWindow) -> Vec<String> {
        window.runner.run_in(|| {
            let queue = QUEUE.with_borrow(|queue| queue.expect("the page has a queue"));
            queue
                .0
                .peek()
                .iter()
                .map(|toast| toast.title.clone())
                .collect()
        })
    }

    #[test]
    fn an_urgent_toast_goes_first_and_escape_dismisses_only_the_one_on_screen() {
        let app = Application::new("local.toasts").window("Toasts", || Toasts(Page.into_element()));
        let mut window = TestWindow::new(app, Size2D::new(600.0, 400.0));
        let toast = |id, title: &str| Toast {
            id,
            title: title.into(),
            button: None,
        };
        window.runner.run_in(|| {
            let queue = QUEUE.with_borrow(|queue| queue.expect("the page has a queue"));
            queue.show_toast(toast(901, "first"));
            queue.show_toast(toast(902, "second"));
            queue.interrupt(toast(903, "urgent"));
            queue.show_toast(toast(901, "first again"));
        });
        settle(&mut window);
        assert_eq!(titles(&window), ["urgent", "first again", "second"]);
        window.runner.press_key(Key::Named(NamedKey::Escape));
        settle(&mut window);
        assert_eq!(titles(&window), ["first again", "second"]);
    }
}

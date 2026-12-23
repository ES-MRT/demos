//! What SwiftUI's `.id` and `.transition` do together: a value that changes leaves while the new one comes.

use std::cell::RefCell;
use std::rc::Rc;

use bk::prelude::*;

/// The value now and the one it replaces, each with how much there is of it, in the animation of the change.
pub fn use_replaced<T: Copy + PartialEq + 'static>(value: Option<T>) -> Vec<(T, f32)> {
    let last = use_hook(|| Rc::new(RefCell::new((value, None, 0u32))));
    let mut last = last.borrow_mut();
    if last.0 != value {
        *last = (value, last.0, last.2 + 1);
    }
    let (now, before, changes) = *last;
    let share = (1.0 + use_animated(changes as f32, Animation::None) - changes as f32).max(0.0);
    let leaving = before
        .filter(|_| share < 1.0)
        .map(|value| (value, 1.0 - share));
    let coming = now.map(|value| (value, share));
    leaving.into_iter().chain(coming).collect()
}

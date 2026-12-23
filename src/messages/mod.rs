//! Messages, a mini app: conversations, bubbles, reactions and effects. Everything happens in memory.

use bk::prelude::*;

/// The conversations beside the one that is open.
#[derive(PartialEq)]
pub struct MessagesDemo;

impl Component for MessagesDemo {
    fn render(&self) -> impl IntoElement {
        rect().expanded()
    }
}

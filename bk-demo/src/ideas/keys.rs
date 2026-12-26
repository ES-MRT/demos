use bk::prelude::*;

/// The step to the right and down that an arrow key stands for.
pub fn arrow(key: &Key) -> Option<(f64, f64)> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some((-1.0, 0.0)),
        Key::Named(NamedKey::ArrowRight) => Some((1.0, 0.0)),
        Key::Named(NamedKey::ArrowUp) => Some((0.0, -1.0)),
        Key::Named(NamedKey::ArrowDown) => Some((0.0, 1.0)),
        _ => None,
    }
}

pub fn is_space(key: &Key) -> bool {
    matches!(key, Key::Character(text) if text == " ")
}

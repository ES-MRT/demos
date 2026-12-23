//! Drives the window of the messages with the pointer and the keyboard, without a window.

use std::time::Duration;

use bk::prelude::*;
use bk::testing::TestWindow;

use super::MessagesDemo;

const FRAME: Duration = Duration::from_millis(16);

fn open(width: f32) -> TestWindow {
    let app =
        Application::new("local.bk-demo.test").window("Messages", || MessagesDemo.into_element());
    let mut window = TestWindow::new(app, Size2D::new(width, 640.0));
    // A frame lays out what the one before it measured.
    window.runner.poll_n(FRAME, 12);
    window
}

/// The middle of the last view a reader calls `name`.
fn place(window: &TestWindow, name: &str) -> Option<(f64, f64)> {
    let views = window.runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let is_it = accessibility
            .builder
            .label()
            .is_some_and(|label| label.contains(name));
        is_it.then(|| node.layout().area.center().to_f64().to_tuple())
    });
    views.last().copied()
}

fn click(window: &mut TestWindow, name: &str) {
    let at = place(window, name).unwrap_or_else(|| panic!("no {name}"));
    window.runner.click_cursor(at);
    window.runner.poll(FRAME, FRAME * 60);
}

fn write(window: &mut TestWindow, name: &str) {
    std::fs::create_dir_all("build/art/messages").unwrap();
    window
        .runner
        .render_to_file(format!("build/art/messages/page-{name}.png"));
}

#[test]
fn a_text_is_written_and_sent() {
    let mut window = open(900.0);
    let field = place(&window, "Message").unwrap();
    window.runner.click_cursor(field);
    window
        .runner
        .write_text("One line that is long enough to need a second line in the field, and then a third one to be quite sure that it grows with the text.");
    window.runner.poll(FRAME, FRAME * 40);
    write(&mut window, "written");
    window.runner.press_key(Key::Named(NamedKey::Enter));
    window.runner.poll(FRAME, FRAME * 40);
    assert!(place(&window, "You: One line").is_some());
    write(&mut window, "sent");
}

#[test]
fn a_reaction_is_picked_and_escape_closes() {
    let mut window = open(900.0);
    let bubble = place(&window, "Are you still awake?").unwrap();
    window.runner.click_cursor(bubble);
    window.runner.click_cursor(bubble);
    window.runner.poll(FRAME, FRAME * 60);
    let question = place(&window, "Question").unwrap();
    window.runner.move_cursor(question);
    window.runner.poll(FRAME, FRAME * 30);
    write(&mut window, "picker");
    window.runner.press_key(Key::Named(NamedKey::Escape));
    window.runner.poll(FRAME, FRAME * 60);
    assert!(place(&window, "Question").is_none());

    click(&mut window, "Picture of a lake");
    assert!(place(&window, "Close Picture").is_some());
    write(&mut window, "zoomed");
    window.runner.press_key(Key::Named(NamedKey::Escape));
    window.runner.poll(FRAME, FRAME * 70);
    assert!(place(&window, "Close Picture").is_none());
    write(&mut window, "back");
}

#[test]
fn another_conversation_opens_and_a_narrow_window_has_no_list() {
    let mut window = open(900.0);
    click(&mut window, "Jonas Berg");
    assert!(place(&window, "Jonas Berg: Eleven").is_some());
    let mut narrow = open(480.0);
    // The list takes a moment to slide out.
    narrow.runner.poll(FRAME, FRAME * 60);
    write(&mut narrow, "narrow");
    assert!(place(&narrow, "Jonas Berg").is_none());
}

#[test]
fn an_arrow_opens_the_next_conversation_whose_field_takes_the_focus() {
    let mut window = open(900.0);
    // From the field, which has the focus.
    click(&mut window, "Mara Okafor, ");
    for _ in 0..2 {
        window.runner.press_key(Key::Named(NamedKey::ArrowDown));
        window.runner.poll(FRAME, FRAME * 60);
        assert!(place(&window, "Jonas Berg: Eleven").is_some());
    }
}

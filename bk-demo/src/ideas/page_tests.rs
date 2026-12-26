//! Drives the pages of the card, the stickers and the gradient without a window.

use std::time::Duration;

use bk::prelude::*;
use bk::testing::TestWindow;

use super::foil_card::FoilCardPage;
use super::living_gradient::LivingGradientPage;
use super::sticker_peel::StickerPeelPage;

fn open(page: fn() -> Element, width: f32, height: f32) -> TestWindow {
    let app = Application::new("local.bk-demo.test").window("Page", page);
    let mut window = TestWindow::new(app, Size2D::new(width, height));
    window.runner.poll(FRAME, FRAME * 60);
    window
}

const FRAME: Duration = Duration::from_millis(16);

/// The middle of the label that says `text`.
fn label(window: &TestWindow, text: &str) -> Option<(f64, f64)> {
    window.runner.find(|node, element| {
        let label = freya_core::elements::label::Label::try_downcast(element)?;
        (label.text == text).then(|| node.layout().area.center().to_f64().to_tuple())
    })
}

fn click(window: &mut TestWindow, text: &str) {
    let place = label(window, text).unwrap_or_else(|| panic!("no {text}"));
    window.runner.click_cursor(place);
    window.runner.poll(FRAME, FRAME * 3);
}

fn write(window: &mut TestWindow, name: &str) {
    std::fs::create_dir_all("build/art/bk").unwrap();
    window
        .runner
        .render_to_file(format!("build/art/bk/{name}.png"));
}

#[test]
fn a_sticker_is_peeled_by_button_key_and_hand() {
    let mut window = open(|| StickerPeelPage.into_element(), 400.0, 340.0);
    click(&mut window, "Peel Off");
    assert!(label(&window, "Stick Down").is_some());
    // The button gave the stage the keyboard.
    window.runner.press_key(Key::Character(" ".into()));
    window.runner.poll(FRAME, FRAME * 60);
    assert!(label(&window, "Peel Off").is_some());

    // The mushroom, dragged by its left edge until the glue lets go.
    write(&mut window, "page-sticker-rest");
    let at = |step: f64| (311.0 + step * 8.0, 122.0 + step * 6.0);
    window.runner.move_cursor(at(0.0));
    window.runner.press_cursor(at(0.0));
    for step in 0..16 {
        window.runner.move_cursor(at(f64::from(step)));
        window.runner.render_to_surface();
        window.runner.poll(FRAME, FRAME);
    }
    window.runner.poll(FRAME, FRAME * 4);
    write(&mut window, "page-sticker-held");
    assert!(label(&window, "Stick Down").is_some());
    assert!(label(&window, "Mushroom").is_some());
    window.runner.release_cursor(at(15.0));
    window.runner.poll(FRAME, FRAME * 4);
    assert!(label(&window, "Peel Off").is_some());
}

#[test]
fn a_card_turns_and_its_menu_replaces_the_segments_when_narrow() {
    let mut window = open(|| FoilCardPage.into_element(), 600.0, 400.0);
    click(&mut window, "Glitter");
    click(&mut window, "Flip Card");
    for _ in 0..30 {
        window.runner.render_to_surface();
    }
    write(&mut window, "page-card-back");
    let mut narrow = open(|| FoilCardPage.into_element(), 420.0, 668.0);
    write(&mut narrow, "page-card-narrow");
    assert!(label(&narrow, "Rainbow").is_some() && label(&narrow, "Glitter").is_none());
}

#[test]
fn a_gradient_follows_its_controls() {
    let mut window = open(|| LivingGradientPage.into_element(), 770.0, 668.0);
    click(&mut window, "Towards");
    window.runner.move_cursor((300.0, 300.0));
    window.runner.poll(FRAME, FRAME * 4);
    write(&mut window, "page-gradient");
}

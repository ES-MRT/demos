use bk::app::Shortcut;
use bk::prelude::*;
use bk::views::bottom_sheet::BottomSheet;
use torin::prelude::Position;

use crate::layout::StatusPage;
use crate::page::Page;

/// A bar at the bottom that opens to a sheet with a click or a drag.
#[derive(PartialEq)]
pub struct BottomSheetPage;

impl Component for BottomSheetPage {
    fn render(&self) -> impl IntoElement {
        let is_open = use_state(|| false);
        BottomSheet::new("Bottom Sheet", is_open, Sheet { is_open })
            .bar("Pull Up Here")
            .child(
                StatusPage::new(Page::BottomSheet, "BottomSheet, PresentationDetent").note(
                    "The kit's sheet drops from the top of a window; this one comes from a bar at the bottom \
                    and follows the pointer. Click the bar or drag it up. Escape, a click outside, \
                    the Close button or a drag down closes it.",
                ),
            )
    }
}

#[derive(PartialEq)]
struct Sheet {
    is_open: State<bool>,
}

impl Component for Sheet {
    fn render(&self) -> impl IntoElement {
        let mut is_open = self.is_open;
        let palette = Palette::current();
        rect()
            .expanded()
            .center()
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Image)
                    .a11y_alt("Pull down to close")
                    .child(
                        Image::system(Symbol::Named("arrow.down"))
                            .font_size(64.0)
                            .font_weight(SymbolWeight::Light)
                            .color(palette.secondary_label),
                    ),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(12.0).right(12.0))
                    .child(
                        Button::new("Close")
                            .label(|| Image::system(Symbol::Named("xmark")).cap_centered())
                            .style(ButtonStyle::glass)
                            .size(ControlSize::Large)
                            .style(|style| ButtonStyle {
                                height: 25.0,
                                shape: Shape::Circle,
                                padding_x: 0.0,
                                ..style
                            })
                            .disabled(!*is_open.read())
                            .keyboard_shortcut(Shortcut::CANCEL_ACTION)
                            .on_press(move |_| is_open.set(false))
                            .help("Close"),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, drag, label, open, press};

    #[test]
    fn a_click_and_a_drag_open_the_sheet_and_escape_closes_it() {
        let mut window = open(|| BottomSheetPage.into_element(), 700.0);
        let top = |window: &_| label(window, "Pull Up Here").map(|(_, y)| y).unwrap();
        let rest = top(&window);
        assert!(rest > 600.0);
        click(&mut window, "Pull Up Here");
        assert!(top(&window) < 150.0);
        press(&mut window, NamedKey::Escape);
        assert_eq!(top(&window), rest);
        drag(&mut window, (350.0, rest), (0.0, -400.0));
        assert!(top(&window) < 150.0);
        drag(&mut window, (350.0, 300.0), (0.0, 350.0));
        assert_eq!(top(&window), rest);
        // Back on the bar, the end of a drag is no click.
        drag(&mut window, (350.0, rest), (0.0, -30.0));
        assert_eq!(top(&window), rest);
        click(&mut window, "Pull Up Here");
        window.runner.click_cursor((350.0, 60.0));
        crate::pages::split_views::driver::settle(&mut window);
        assert_eq!(top(&window), rest);
    }
}

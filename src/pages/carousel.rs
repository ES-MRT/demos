use bk::prelude::*;
use bk::views::pages::PageView;

use super::split_views::Unavailable;
use crate::layout::{StatusPage, run_demo_button};
use crate::page::Page;

/// Pages side by side that stop at each page.
#[derive(PartialEq)]
pub struct CarouselPage;

impl Component for CarouselPage {
    fn render(&self) -> impl IntoElement {
        let page = use_state(|| 0usize);
        let orientation = use_state(|| 0usize);
        let indicators = use_state(|| 0usize);
        let scroll_wheel = use_state(|| true);
        let long_swipes = use_state(|| false);
        let lines = *indicators.read() == 1;
        PageView::new("Page", page)
            .axis(match *orientation.read() {
                1 => Axis::Vertical,
                _ => Axis::Horizontal,
            })
            .scroll_wheel(*scroll_wheel.read())
            .long_swipes(*long_swipes.read())
            .style(move |style| if lines { style.lines() } else { style })
            .page(Introduction)
            .page(Options {
                orientation,
                indicators,
                scroll_wheel,
                long_swipes,
            })
            .page(LastPage { page })
    }
}

#[derive(PartialEq)]
struct Introduction;

impl Component for Introduction {
    fn render(&self) -> impl IntoElement {
        StatusPage::new(Page::Carousel, "PageView, PageViewStyle::lines")
            .note(
                "The pages are placed by one animated number that stops at each page, and the dots light up as it passes them. Turn the pages with a swipe, a mouse drag or a wheel, or with the arrow keys while the dots have the focus.",
            )
    }
}

#[derive(PartialEq)]
struct Options {
    orientation: State<usize>,
    indicators: State<usize>,
    scroll_wheel: State<bool>,
    long_swipes: State<bool>,
}

impl Component for Options {
    fn render(&self) -> impl IntoElement {
        let mut height = use_state(|| 0.0f32);
        let choice = |title: &'static str, choice: State<usize>, items: [&'static str; 2]| {
            Row::new(title).control(
                items
                    .into_iter()
                    .fold(PopUpButton::new(title, choice), PopUpButton::item),
            )
        };
        let form = Form::new().section(
            Section::new()
                .row(choice(
                    "Orientation",
                    self.orientation,
                    ["Horizontal", "Vertical"],
                ))
                .row(choice(
                    "Page Indicators",
                    self.indicators,
                    ["Dots", "Lines"],
                ))
                .row(Row::toggle("Scroll Wheel", self.scroll_wheel))
                .row(Row::toggle("Long Swipes", self.long_swipes)),
        );
        // The kit's form fills the height it gets and has its own height only in a scroll view, which takes that height here.
        rect()
            .width(Size::fill())
            .max_width(Size::px(440.0))
            .height(Size::px(height.read().max(1.0)))
            .child(
                ScrollView::new().child(
                    rect()
                        .width(Size::fill())
                        .on_sized(move |event: Event<SizedEventData>| {
                            height.set_if_modified(event.area.height())
                        })
                        .child(form.style(|style| FormStyle {
                            padding: [20.0; 4],
                            ..style
                        })),
                ),
            )
    }
}

#[derive(PartialEq)]
struct LastPage {
    page: State<usize>,
}

impl Component for LastPage {
    fn render(&self) -> impl IntoElement {
        let mut page = self.page;
        Unavailable::new("Another Page", "book.pages")
            .description("This is the last one.")
            .actions(run_demo_button("Return to First Page", move |_| {
                page.set(0)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, drag, label, open, press};

    #[test]
    fn a_drag_the_keys_and_the_button_turn_pages() {
        let mut window = open(|| CarouselPage.into_element(), 700.0);
        let shows = |window: &_, text: &str| {
            label(window, text).is_some_and(|(x, _)| (0.0..700.0).contains(&x))
        };
        drag(&mut window, (500.0, 100.0), (-400.0, 0.0));
        assert!(shows(&window, "Orientation"));
        window.runner.click_cursor((350.0, 644.0));
        press(&mut window, NamedKey::ArrowRight);
        assert!(shows(&window, "Another Page"));
        press(&mut window, NamedKey::ArrowUp);
        assert!(shows(&window, "Orientation"));
        // A drag that starts and ends on a control does not press it.
        let row = label(&window, "Horizontal").unwrap();
        drag(&mut window, row, (-400.0, 0.0));
        click(&mut window, "Return to First Page");
        assert!(shows(&window, "Carousel"));
    }
}

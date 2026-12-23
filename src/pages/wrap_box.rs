use bk::prelude::*;
use torin::prelude::{Content, Gaps};

use crate::layout::form_page;
use crate::page::Page;
use crate::symbols::SystemImage;

const WORDS: &str = "Lorem Ipsum Dolor Sit Amet Consectetur Adipiscing Elit Sed Do Eiusmod Tempor \
    Incididunt Ut Labore Et Dolore Magna Aliqua Ut Enim Ad Minim Veniam Quis Nostrud Exercitation \
    Ullamco Laboris Nisi Ut Aliquip Ex Ea Commodo Consequat Duis Aute Irure Dolor In Reprehenderit \
    In Voluptate Velit Esse Cillum Dolore Eu Fugiat Nulla Pariatur Excepteur Sint Occaecat \
    Cupidatat Non Proident Sunt In Culpa Qui Officia Deserunt Mollit Anim Id Est Laborum Sed Ut \
    Perspiciatis Unde Omnis Iste Natus Error Sit Voluptatem";

const INITIAL: usize = 10;
const SPACING: f32 = 6.0;
const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

/// Tags that go on in a new line when one does not fit.
#[derive(PartialEq)]
pub struct WrapBoxPage;

impl Component for WrapBoxPage {
    fn render(&self) -> impl IntoElement {
        form_page(
            Page::WrapBox,
            "FlowLayout, AnimatedLayout",
            None,
            [Section::new().illustration(
                rect()
                    .width(Size::fill())
                    .padding((14.0, 10.0))
                    .child(TagFlow),
            )],
        )
    }
}

/// The tags, each its place in the endless repetition of the words, and the button that adds one.
#[derive(PartialEq)]
struct TagFlow;

impl Component for TagFlow {
    fn render(&self) -> impl IntoElement {
        let tags = use_state(|| (0..INITIAL).collect::<Vec<_>>());
        let views = tags.read().clone().into_iter().map(|word| {
            rect()
                .key(word)
                .child(TagView { word, tags })
                .into_element()
        });
        AnimatedLayout::new(FlowLayout::new(SPACING), SNAPPY)
            .children(views)
            .child(rect().key("add").child(AddButton { tags }))
    }
}

#[derive(PartialEq)]
struct TagView {
    word: usize,
    tags: State<Vec<usize>>,
}

impl Component for TagView {
    fn render(&self) -> impl IntoElement {
        let (word, mut tags) = (self.word, self.tags);
        let title = WORDS
            .split_whitespace()
            .cycle()
            .nth(word % WORDS.split_whitespace().count())
            .unwrap_or_default();
        let palette = Palette::current();
        rect()
            .direction(Direction::Horizontal)
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .padding(Gaps::new(2.0, 4.0, 2.0, 12.0))
            .corner_radius(12.0)
            .background(color(Rgba {
                a: 0.1,
                ..palette.label
            }))
            .child(Text::new(title).font(BODY).line_limit(1))
            .child(
                Button::new(format!("Remove {title}"))
                    .label(move || {
                        SystemImage::new("xmark")
                            .image_scale(ImageScale::Small)
                            .color(palette.secondary_label)
                            .centered()
                    })
                    .style(|style| ButtonStyle {
                        height: 20.0,
                        padding_x: 0.0,
                        ..style.borderless()
                    })
                    .width(Size::px(20.0))
                    .on_press(move |_| tags.write().retain(|tag| *tag != word))
                    .help(format!("Remove {title}")),
            )
    }
}

#[derive(PartialEq)]
struct AddButton {
    tags: State<Vec<usize>>,
}

impl Component for AddButton {
    fn render(&self) -> impl IntoElement {
        let mut tags = self.tags;
        let mut next = use_state(|| INITIAL);
        Button::new("Add Tag")
            .label(|| SystemImage::new("plus").centered())
            .style(|style| ButtonStyle {
                height: 21.0,
                ..style.circular()
            })
            .on_press(move |_| {
                tags.write().push(*next.peek());
                *next.write() += 1;
            })
            .help("Add Tag")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{label, open, settle};

    #[test]
    fn a_tag_leaves_and_a_new_one_comes_last() {
        let mut window = open(|| WrapBoxPage.into_element(), 640.0);
        let (lorem, ipsum) = (
            label(&window, "Lorem").unwrap(),
            label(&window, "Ipsum").unwrap(),
        );
        let width = window
            .runner
            .find(|node, element| {
                let text = freya_core::elements::label::Label::try_downcast(element)?;
                (text.text == "Lorem").then(|| node.layout().area.width())
            })
            .unwrap();
        let remove = lorem.0 + f64::from(width) / 2.0 + 10.0;
        window.runner.click_cursor((remove, lorem.1));
        settle(&mut window);
        assert!(label(&window, "Lorem").is_none());
        let moved = label(&window, "Ipsum").unwrap();
        assert!(moved.0 < ipsum.0 && moved.0 > 0.0, "{moved:?} {ipsum:?}");
        assert!(label(&window, "Eiusmod").is_none());
    }
}

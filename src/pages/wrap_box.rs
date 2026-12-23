use std::collections::HashMap;
use std::ops::Range;

use bk::prelude::*;
use torin::prelude::{Content, Gaps, Position};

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
            "Position, Text, Button",
            Some(
                "The kit has no view that wraps its items into lines. This is a small custom layout.",
            ),
            [Section::new().illustration(
                rect()
                    .width(Size::fill())
                    .padding((14.0, 10.0))
                    .child(TagFlow),
            )],
        )
    }
}

/// A tag is its place in the endless repetition of the words. One that `leaves` fades out where it was.
#[derive(Clone, Copy, PartialEq)]
struct Tag {
    word: usize,
    leaves: bool,
}

/// The tags and, as the item without a word, the button that adds one.
#[derive(PartialEq)]
struct TagFlow;

impl Component for TagFlow {
    fn render(&self) -> impl IntoElement {
        let tags = use_state(|| {
            (0..INITIAL)
                .map(|word| Tag {
                    word,
                    leaves: false,
                })
                .collect::<Vec<_>>()
        });
        let mut width = use_state(|| 0.0f32);
        let sizes = use_state(HashMap::<Option<usize>, Size2D>::new);
        let mut is_placed = use_state(|| false);

        let items: Vec<Option<usize>> = tags
            .read()
            .iter()
            .filter(|tag| !tag.leaves)
            .map(|tag| Some(tag.word))
            .chain([None])
            .collect();
        let known: Option<Vec<Size2D>> = items
            .iter()
            .map(|item| sizes.read().get(item).copied())
            .collect();
        let available = *width.read();
        let placed = known
            .filter(|_| available > 0.0)
            .map(|sizes| flow(&sizes, SPACING, SPACING, available));
        let height = use_animated(
            placed.as_ref().map_or(0.0, |(_, height)| *height),
            if *is_placed.read() {
                SNAPPY
            } else {
                Animation::None
            },
        );
        let is_known = placed.is_some();
        use_side_effect_with_deps(&is_known, move |known| is_placed.set_if_modified(*known));
        let item = |word: Option<usize>, leaves: bool| FlowItem {
            word,
            leaves,
            place: placed.as_ref().and_then(|(places, _)| {
                let index = items.iter().position(|item| *item == word)?;
                Some(places[index])
            }),
            available,
            sizes,
            tags,
        };
        rect()
            .width(Size::fill())
            .height(Size::px(height))
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .children(
                tags.read()
                    .iter()
                    .map(|tag| item(Some(tag.word), tag.leaves).into_element()),
            )
            .child(item(None, false))
    }
}

/// Moves its tag or the button to `place` and measures it. Without a place it stays where it was.
#[derive(PartialEq)]
struct FlowItem {
    word: Option<usize>,
    leaves: bool,
    place: Option<(f32, f32)>,
    available: f32,
    sizes: State<HashMap<Option<usize>, Size2D>>,
    tags: State<Vec<Tag>>,
}

impl Component for FlowItem {
    fn render(&self) -> impl IntoElement {
        let (word, leaves, mut sizes, mut tags) = (self.word, self.leaves, self.sizes, self.tags);
        let mut last = use_state(|| None::<(f32, f32)>);
        let place = self.place.or(*last.peek());
        let has_moved = last.peek().is_some();
        use_side_effect_with_deps(&place, move |place| last.set_if_modified(*place));
        let (x, y) = place.unwrap_or_default();
        let movement = if has_moved { SNAPPY } else { Animation::None };
        let x = use_animated(x, movement);
        let y = use_animated(y, movement);
        let is_new = word.is_some_and(|word| word >= INITIAL);
        let opacity = use_animated(
            f32::from(place.is_some() && !leaves),
            if is_new || leaves {
                SNAPPY
            } else {
                Animation::None
            },
        );
        let is_gone = leaves && opacity <= 0.01;
        use_side_effect_with_deps(&is_gone, move |is_gone| {
            if *is_gone {
                tags.write().retain(|tag| Some(tag.word) != word);
                sizes.write().remove(&word);
            }
        });
        rect()
            .position(Position::new_absolute().left(x).top(y))
            .opacity(opacity.clamp(0.0, 1.0))
            .interactive(!leaves)
            .max_width(Size::px(self.available.max(1.0)))
            .on_sized(move |event: Event<SizedEventData>| {
                let size = event.area.size;
                if sizes.peek().get(&word) != Some(&size) {
                    sizes.write().insert(word, size);
                }
            })
            .child(match word {
                Some(word) => TagView { word, tags }.into_element(),
                None => AddButton { tags }.into_element(),
            })
    }

    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.word)
    }
}

#[derive(PartialEq)]
struct TagView {
    word: usize,
    tags: State<Vec<Tag>>,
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
                    .on_press(move |_| {
                        if let Some(tag) = tags.write().iter_mut().find(|tag| tag.word == word) {
                            tag.leaves = true;
                        }
                    })
                    .help(format!("Remove {title}")),
            )
    }
}

#[derive(PartialEq)]
struct AddButton {
    tags: State<Vec<Tag>>,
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
                tags.write().push(Tag {
                    word: *next.peek(),
                    leaves: false,
                });
                *next.write() += 1;
            })
            .help("Add Tag")
    }
}

/// The items of each line. An item wider than the line gets a line of its own.
fn lines(widths: &[f32], spacing: f32, available: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut used = 0.0;
    for (index, width) in widths.iter().enumerate() {
        if index > start && used + spacing + width > available {
            lines.push(start..index);
            start = index;
        }
        used = if index == start {
            *width
        } else {
            used + spacing + width
        };
    }
    if start < widths.len() {
        lines.push(start..widths.len());
    }
    lines
}

/// Where each item goes, side by side from the leading edge and centred in its line, and the height of all lines.
fn flow(
    sizes: &[Size2D],
    spacing: f32,
    line_spacing: f32,
    available: f32,
) -> (Vec<(f32, f32)>, f32) {
    let widths: Vec<f32> = sizes.iter().map(|size| size.width).collect();
    let mut places = Vec::new();
    let mut y = 0.0;
    for line in lines(&widths, spacing, available) {
        let line = &sizes[line];
        let height = line.iter().map(|size| size.height).fold(0.0, f32::max);
        let mut x = 0.0;
        for size in line {
            places.push((x, y + (height - size.height) / 2.0));
            x += size.width + spacing;
        }
        y += height + line_spacing;
    }
    (places, (y - line_spacing).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{label, open, settle};

    #[test]
    fn an_item_that_does_not_fit_starts_a_line() {
        let at = |widths: &[f32]| lines(widths, 5.0, 100.0);
        assert!(at(&[]).is_empty());
        assert_eq!(at(&[45.0, 50.0]), [0..2]);
        assert_eq!(at(&[45.0, 51.0]), [0..1, 1..2]);
        assert_eq!(at(&[200.0, 10.0, 10.0]), [0..1, 1..3]);
        assert_eq!(at(&[10.0, 200.0, 10.0]), [0..1, 1..2, 2..3]);
        assert_eq!(lines(&[45.0, 51.0], 5.0, f32::INFINITY), [0..2]);
    }

    #[test]
    fn a_lower_item_is_centred_in_its_line() {
        let sizes = [Size2D::new(40.0, 24.0), Size2D::new(20.0, 20.0)];
        assert_eq!(
            flow(&sizes, 6.0, 6.0, 100.0),
            (vec![(0.0, 0.0), (46.0, 2.0)], 24.0)
        );
        assert_eq!(flow(&sizes, 6.0, 6.0, 50.0).1, 50.0);
    }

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

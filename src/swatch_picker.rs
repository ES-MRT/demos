use bk::interaction::use_interaction;
use bk::prelude::*;
use torin::prelude::Position;

/// Round swatches in a row, one of them chosen.
#[derive(PartialEq)]
pub struct SwatchPicker {
    title: &'static str,
    selection: State<usize>,
    swatches: Vec<(&'static str, Fill)>,
    on_select: Option<Callback<(), ()>>,
}

impl SwatchPicker {
    pub fn new(title: &'static str, selection: State<usize>) -> Self {
        Self {
            title,
            selection,
            swatches: Vec::new(),
            on_select: None,
        }
    }

    pub fn swatch(mut self, name: &'static str, fill: impl Into<Fill>) -> Self {
        self.swatches.push((name, fill.into()));
        self
    }

    /// Called for every choice, also of the swatch that is chosen already.
    pub fn on_select(mut self, action: impl Into<Callback<(), ()>>) -> Self {
        self.on_select = Some(action.into());
        self
    }
}

impl Component for SwatchPicker {
    fn render(&self) -> impl IntoElement {
        let mut selection = self.selection;
        let chosen = *selection.read();
        HStack::new()
            .spacing(7.0)
            .a11y_role(AccessibilityRole::RadioGroup)
            .a11y_alt(self.title)
            .children(self.swatches.iter().enumerate().map(|(index, swatch)| {
                let on_select = self.on_select.clone();
                SwatchButton {
                    name: swatch.0,
                    fill: swatch.1.clone(),
                    is_chosen: index == chosen,
                    choose: Callback::new(move |()| {
                        selection.set(index);
                        if let Some(on_select) = &on_select {
                            on_select.call(());
                        }
                    }),
                }
                .into_element()
            }))
    }
}

#[derive(PartialEq)]
struct SwatchButton {
    name: &'static str,
    fill: Fill,
    is_chosen: bool,
    choose: Callback<(), ()>,
}

impl Component for SwatchButton {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let ink = Palette::current().label;
        let rim = Rgba {
            a: ink.a * 0.25,
            ..ink
        };
        let (choose, is_chosen) = (self.choose.clone(), self.is_chosen);
        let ring = |width: f32, color: Rgba| {
            Border::new()
                .width(width)
                .alignment(BorderAlignment::Inner)
                .fill(bk::theme::color(color))
        };
        let disc = rect()
            .position(Position::new_absolute().left(3.0).top(3.0))
            .width(Size::px(20.0))
            .height(Size::px(20.0))
            .corner_radius(10.0)
            .background(self.fill.clone())
            .border(ring(1.0, rim));
        let button = interaction
            .attach(rect(), true)
            .a11y_role(AccessibilityRole::RadioButton)
            .a11y_alt(self.name)
            .a11y_builder(move |node| node.set_selected(is_chosen))
            .width(Size::px(26.0))
            .height(Size::px(26.0))
            .corner_radius(13.0)
            .on_press(move |_| choose.call(()))
            .maybe(is_chosen, |view| view.border(ring(2.0, ink)))
            .child(disc);
        // Around the button: the tooltip's handlers would take the place of its own.
        rect()
            .child(interaction.focus_ring(button, 13.0))
            .help(self.name)
    }
}

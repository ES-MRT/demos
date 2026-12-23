mod controls;
mod gpu;
mod ideas;
mod launch;
mod layout;
mod main_window;
mod page;
mod pages;
mod stage_drag;
mod swatch_picker;
mod symbols;
mod toasts;

use bk::platform::WindowControls;
use bk::prelude::*;

use crate::page::DemoWindow;

fn main() -> Result<(), RunError> {
    Application::new("local.bk-demo")
        .window("BK-Demo", main_window::main_window)
        .options(|window| {
            window
                .size((1000, 720))
                .min_size(Some((360, 360)))
                .window_style(WindowStyle::HiddenTitleBar)
        })
        .scene(
            WindowGroup::for_value("demo", "Demo", |demo: DemoWindow| {
                use_hook(|| WindowControls::get().set_content_size(demo.size()));
                demo.content()
            })
            .options(|window| {
                window
                    .size((800, 640))
                    .min_size(Some((360, 300)))
                    .window_style(WindowStyle::HiddenTitleBar)
            }),
        )
        .commands(Commands::new())
        .run()
}

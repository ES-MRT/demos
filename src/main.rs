mod animation_player;
mod color_mix;
mod commands;
mod controls;
mod debug_info;
mod gpu;
mod grouped;
mod ideas;
mod launch;
mod layout;
mod main_window;
mod messages;
mod page;
mod pages;
mod shortcuts_window;
mod stage_drag;
mod swatch_picker;
mod symbols;
mod system_type;
mod toasts;

use bk::platform::WindowControls;
use bk::prelude::*;

use crate::page::DemoWindow;
use crate::pages::tab_view;

fn main() -> Result<(), RunError> {
    Application::new("local.bk-demo")
        .name("BK-Demo")
        // One window, as SwiftUI's `Window`: the File menu gets no "New Window".
        .scene(
            Window::new("main", "BK-Demo", main_window::main_window).options(|window| {
                window
                    .size((1000, 720))
                    .min_size(Some((360, 360)))
                    .window_style(WindowStyle::HiddenTitleBar)
            }),
        )
        .scene(
            WindowGroup::for_value("demo", "Demo", |demo: DemoWindow| {
                commands::use_commands();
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
        .scene(
            Window::new("about", "About BK-Demo", pages::about_dialog::about_window).options(
                |window| {
                    window
                        .size((420, 592))
                        .window_style(WindowStyle::HiddenTitleBar)
                        .window_resizability(WindowResizability::ContentSize)
                },
            ),
        )
        .scene(
            Window::new(
                "shortcuts",
                "Keyboard Shortcuts",
                shortcuts_window::shortcuts_window,
            )
            .options(|window| {
                window
                    .size((540, 620))
                    .window_style(WindowStyle::HiddenTitleBar)
            }),
        )
        .scene(
            Settings::new(pages::settings::settings_window).options(|window| {
                window
                    .window_style(WindowStyle::HiddenTitleBar)
                    .window_resizability(WindowResizability::ContentSize)
            }),
        )
        .scene(tab_view::scene())
        .scene(tab_view::tab_scene())
        .commands(tab_view::commands(commands::commands()))
        .run()
}

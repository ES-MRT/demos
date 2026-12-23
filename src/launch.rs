//! The launch arguments of the Swift demo: `-page <page>`, `-window <demo>`, `-appearance light|dark`, `-study YES`.

pub fn argument(name: &str) -> Option<String> {
    let mut arguments =
        std::env::args().skip_while(|argument| argument.strip_prefix('-') != Some(name));
    arguments.nth(1)
}

/// The look of every window of the app; `None` follows the system. The kit follows the app's appearance.
#[cfg(target_os = "macos")]
pub fn set_appearance(is_dark: Option<bool>) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    };

    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    // SAFETY: AppKit's own constants, set before the app starts.
    let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let appearance = is_dark
        .and_then(|is_dark| NSAppearance::appearanceNamed(if is_dark { dark } else { light }));
    NSApplication::sharedApplication(main_thread).setAppearance(appearance.as_deref());
}

/// Elsewhere each window takes the look itself, in [`use_look`].
#[cfg(not(target_os = "macos"))]
pub fn set_appearance(_: Option<bool>) {}

/// The look of this window where the app has none of its own: the launch argument until another look is `kept`.
#[cfg(not(target_os = "macos"))]
pub fn use_look(kept: bk::prelude::State<String>, is_dark: fn(&str) -> Option<bool>) {
    use std::sync::OnceLock;

    use ctappearance::ColorScheme;

    static AT_LAUNCH: OnceLock<String> = OnceLock::new();
    bk::theme::use_appearance(move |config| {
        let kept = kept.read();
        let look = match argument("appearance") {
            Some(look) if *AT_LAUNCH.get_or_init(|| kept.clone()) == *kept => look,
            _ => kept.clone(),
        };
        if let Some(is_dark) = is_dark(&look) {
            config.automatic_scheme = false;
            config.dark_tint = false;
            config.color_scheme = match is_dark {
                true => ColorScheme::Dark,
                false => ColorScheme::Light,
            };
        }
    });
}

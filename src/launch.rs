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

/// On Linux the desktop's appearance portal decides.
#[cfg(not(target_os = "macos"))]
pub fn set_appearance(_: Option<bool>) {}

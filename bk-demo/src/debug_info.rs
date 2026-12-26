//! Facts for a bug report. They leave out names, serial numbers, paths and language settings.

use bk::prelude::*;

/// The text of `key` in the app's Info.plist, which also Linux builds take the version from.
pub fn info(key: &str) -> Option<&'static str> {
    let (_, rest) = include_str!("../Info.plist").split_once(&format!("<key>{key}</key>"))?;
    let (_, rest) = rest.split_once("<string>")?;
    rest.split_once("</string>").map(|(value, _)| value)
}

pub fn version() -> &'static str {
    info("CFBundleShortVersionString").unwrap_or("unknown")
}

type Fact = (&'static str, String);

/// Reads the look and the screen of the window that calls it, so call it in a component.
pub fn text() -> String {
    let resolved = bk::theme::resolved();
    let scale = *Platform::get().current_window().scale_factor.peek();
    let look = if resolved.scheme.is_dark() {
        "dark"
    } else {
        "light"
    };
    let configuration = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let has = |variable: &str| yes_no(std::env::var_os(variable).is_some());
    let is_sandboxed = has("APP_SANDBOX_CONTAINER_ID") == "yes" || has("FLATPAK_ID") == "yes";
    // Apple's name for it.
    let architecture = match std::env::consts::ARCH {
        "aarch64" if cfg!(target_os = "macos") => "arm64",
        name => name,
    };
    let mut hardware = vec![("Architecture", architecture.to_string())];
    hardware.extend(graphics().map(|name| ("Graphics", name)));
    hardware.push(("Display scale", format!("{scale:?}")));
    format_facts(
        &format!(
            "BK-Demo {} ({})",
            version(),
            info("CFBundleVersion").unwrap_or("no build number")
        ),
        &[
            (
                "Built for",
                vec![target(), ("Configuration", configuration.into())],
            ),
            ("Running on", system()),
            ("Hardware", hardware),
            (
                "Appearance",
                vec![
                    ("Look", look.into()),
                    ("Increase contrast", yes_no(resolved.contrast)),
                    ("Reduce transparency", yes_no(resolved.reduce_transparency)),
                    ("Reduce motion", yes_no(resolved.reduced_motion)),
                ],
            ),
            (
                "Environment",
                vec![
                    ("Sandbox", yes_no(is_sandboxed)),
                    ("Started by Cargo", has("CARGO")),
                ],
            ),
        ],
    )
}

fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.into()
}

fn format_facts(title: &str, blocks: &[(&str, Vec<Fact>)]) -> String {
    let blocks = blocks.iter().map(|(heading, facts)| {
        let facts = facts
            .iter()
            .map(|(key, value)| format!("\n- {key}: {value}"));
        format!("\n\n{heading}:{}", facts.collect::<String>())
    });
    format!("{title}{}\n", blocks.collect::<String>())
}

#[cfg(target_os = "macos")]
fn target() -> Fact {
    let minimum = info("LSMinimumSystemVersion").unwrap_or("unknown");
    ("Minimum macOS", minimum.into())
}

#[cfg(target_os = "macos")]
fn system() -> Vec<Fact> {
    let system = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
    let version = [
        system.majorVersion,
        system.minorVersion,
        system.patchVersion,
    ];
    // SAFETY: a constant of AppKit, set before the app starts.
    let kit = unsafe { objc2_app_kit::NSAppKitVersionNumber };
    vec![
        ("macOS", version.map(|part| part.to_string()).join(".")),
        ("AppKit", kit.to_string()),
    ]
}

#[cfg(target_os = "macos")]
fn graphics() -> Option<String> {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSString;

    #[link(name = "Metal", kind = "framework")]
    unsafe extern "C" {
        fn MTLCreateSystemDefaultDevice() -> *mut AnyObject;
    }
    // SAFETY: the function gives a device the caller owns, or null, and `name` of an MTLDevice is an NSString.
    unsafe {
        let device = Retained::from_raw(MTLCreateSystemDefaultDevice())?;
        let name: Retained<NSString> = objc2::msg_send![&*device, name];
        Some(name.to_string())
    }
}

#[cfg(not(target_os = "macos"))]
fn target() -> Fact {
    ("System", std::env::consts::OS.into())
}

#[cfg(not(target_os = "macos"))]
fn system() -> Vec<Fact> {
    let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let name = release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .unwrap_or("unknown");
    vec![("Desktop system", name.trim_matches('"').into())]
}

#[cfg(not(target_os = "macos"))]
fn graphics() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facts_are_listed_under_their_heading() {
        let facts = vec![
            ("Look", "dark".to_string()),
            ("Reduce motion", yes_no(false)),
        ];
        assert_eq!(
            format_facts("BK-Demo 1.0 (1)", &[("Appearance", facts)]),
            "BK-Demo 1.0 (1)\n\nAppearance:\n- Look: dark\n- Reduce motion: no\n"
        );
    }

    #[test]
    fn the_plist_names_the_version() {
        assert_eq!(version(), "1.0");
        assert_eq!(info("NoSuchKey"), None);
    }
}

//! The open tabs of the Tab View demo. macOS shows every tab as a window of a tab group.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::Duration;

use bk::platform::{Timers, WindowControls};
use bk::prelude::*;

use super::tab_view::Tab;

/// Windows with this identifier can be tabs of one window.
pub const TABBING: &str = "tab-view-demo";

/// Whether the system tells the order of the tabs. The kit does not, so on Linux what needs it is disabled.
pub const HAS_ORDER: bool = cfg!(target_os = "macos");

struct Open {
    id: u32,
    tab: State<Tab>,
    controls: WindowControls,
    #[cfg(target_os = "macos")]
    native: native::Native,
}

/// A tab that waits for its window, and its place when that is not the last one.
type Waiting = (Tab, Option<usize>);

thread_local! {
    static OPEN: RefCell<Vec<Open>> = const { RefCell::new(Vec::new()) };
    static WAITING: RefCell<VecDeque<Waiting>> = const { RefCell::new(VecDeque::new()) };
    /// The app's timers. AppKit calls outside a component, where they cannot be asked for.
    static TIMERS: RefCell<Option<Timers>> = const { RefCell::new(None) };
    static NEXT: Cell<u32> = const { Cell::new(1) };
    static GROUPS: State<Vec<Vec<u32>>> = State::create_global(Vec::new());
}

/// Runs `work` once the kit is idle: AppKit calls the kit back while tabs move, which a kit that is drawing misses.
pub fn soon(work: impl Fn() + 'static) {
    TIMERS.with_borrow(|timers| {
        if let Some(timers) = timers {
            timers.after(Duration::ZERO, work);
        }
    });
}

/// The next window shows `tab`, at `place` when that is not the last one.
pub fn expect(tab: Tab, place: Option<usize>) {
    WAITING.with_borrow_mut(|waiting| waiting.push_back((tab, place)));
}

/// Gives the window being made its tab. `alone` runs when it did not join other tabs.
pub fn register(alone: impl Fn() + 'static) -> (u32, State<Tab>) {
    TIMERS.set(Some(Timers::get()));
    let id = NEXT.get();
    NEXT.set(id + 1);
    let (tab, place) = WAITING
        .with_borrow_mut(VecDeque::pop_front)
        .unwrap_or_else(|| (Tab::new(), None));
    let tab = State::create_global(tab);
    let open = Open {
        id,
        tab,
        controls: WindowControls::get(),
        #[cfg(target_os = "macos")]
        native: native::Native::find(),
    };
    OPEN.with_borrow_mut(|all| all.push(open));
    soon(move || {
        #[cfg(target_os = "macos")]
        native::take_over(id);
        refresh();
        match place {
            Some(place) => move_to(id, place),
            None if HAS_ORDER && order(id).len() == 1 => alone(),
            None => {}
        }
    });
    (id, tab)
}

pub fn unregister(id: u32) {
    let gone = OPEN.with_borrow_mut(|all| {
        let at = all.iter().position(|open| open.id == id)?;
        Some(all.remove(at))
    });
    soon(move || {
        // The window still calls its delegate while it closes, so the delegate goes after that.
        let _ = &gone;
        refresh();
    });
}

/// The tabs of the window that shows `id`, from left to right; a component that asks is drawn again when they change.
pub fn order(id: u32) -> Vec<u32> {
    let groups = GROUPS.with(|groups| *groups);
    let groups = groups.read();
    let group = groups.iter().find(|group| group.contains(&id));
    group.cloned().unwrap_or_else(|| vec![id])
}

/// Which of `tabs` are pinned.
pub fn pinned(tabs: &[u32]) -> Vec<bool> {
    let is_pinned = |id: &u32| tab(*id).is_some_and(|tab| tab.read().is_pinned);
    tabs.iter().map(is_pinned).collect()
}

fn tab(id: u32) -> Option<State<Tab>> {
    OPEN.with_borrow(|all| all.iter().find(|open| open.id == id).map(|open| open.tab))
}

fn controls(id: u32) -> Option<WindowControls> {
    OPEN.with_borrow(|all| {
        let open = all.iter().find(|open| open.id == id);
        open.map(|open| open.controls.clone())
    })
}

pub fn select(id: u32) {
    if let Some(controls) = controls(id) {
        controls.make_key_and_order_front();
    }
}

pub fn close(id: u32) {
    if let Some(controls) = controls(id) {
        controls.close();
    }
}

#[cfg(target_os = "macos")]
pub use native::{move_to, move_to_new_window, refresh, show_overview, update};

#[cfg(not(target_os = "macos"))]
mod other {
    pub fn move_to(_: u32, _: usize) {}
    pub fn move_to_new_window(_: u32) {}
    pub fn show_overview(_: u32) {}
    pub fn refresh() {}
    pub fn update(_: u32) {}
}
#[cfg(not(target_os = "macos"))]
pub use other::{move_to, move_to_new_window, refresh, show_overview, update};

#[cfg(target_os = "macos")]
mod native {
    use bk::prelude::*;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel};
    use objc2::{
        AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
    };
    use objc2_app_kit::{
        NSAccessibility, NSApplication, NSAttributedStringAttachmentConveniences, NSBeep, NSButton,
        NSColor, NSControlSize, NSEventType, NSImage, NSImageSymbolConfiguration,
        NSProgressIndicator, NSProgressIndicatorStyle, NSStackView, NSTextAttachment, NSView,
        NSWindow, NSWindowButton, NSWindowDelegate, NSWindowTabGroup,
    };
    use objc2_foundation::{
        NSArray, NSAttributedString, NSKeyValueObservingOptions, NSMutableAttributedString,
        NSObjectNSKeyValueObserverRegistration, NSString, ns_string,
    };

    use super::{GROUPS, OPEN, RefCell, TABBING, Tab, close, order, soon, tab};

    /// What AppKit has of a tab.
    pub struct Native {
        window: Option<Retained<NSWindow>>,
        /// The window does not keep its delegate.
        delegate: Option<Retained<TabDelegate>>,
    }

    impl Native {
        /// The window that is being made is the only one with the demo's identifier and no tab yet.
        pub fn find() -> Self {
            let is_known = |window: &NSWindow| {
                OPEN.with_borrow(|all| {
                    let mut windows = all.iter().filter_map(|open| open.native.window.as_deref());
                    windows.any(|known| std::ptr::eq(known, window))
                })
            };
            let windows = MainThreadMarker::new()
                .map(|main_thread| NSApplication::sharedApplication(main_thread).windows());
            Self {
                window: windows.into_iter().flatten().find(|window| {
                    window.tabbingIdentifier().to_string() == TABBING && !is_known(window)
                }),
                delegate: None,
            }
        }
    }

    pub struct DelegateIvars {
        id: u32,
        /// The delegate the kit gave the window. It answers all but what the demo changes.
        kit: Retained<ProtocolObject<dyn NSWindowDelegate>>,
    }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements, and the class implements no `Drop`.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "BKDemoTabDelegate"]
        #[ivars = DelegateIvars]
        pub struct TabDelegate;

        // SAFETY: TabDelegate is an NSObject subclass.
        unsafe impl NSObjectProtocol for TabDelegate {}

        // SAFETY: the method keeps the selector and signature of NSWindowDelegate.
        unsafe impl NSWindowDelegate for TabDelegate {
            /// Closing a single tab, unlike closing its window, spares pinned tabs.
            #[unsafe(method(windowShouldClose:))]
            fn window_should_close(&self, window: &NSWindow) -> bool {
                !self.is_pinned() && self.ivars().kit.windowShouldClose(window)
            }
        }

        impl TabDelegate {
            #[unsafe(method(respondsToSelector:))]
            fn responds(&self, selector: Sel) -> bool {
                // SAFETY: NSObject's own answer for this class.
                let own: bool = unsafe { msg_send![super(self), respondsToSelector: selector] };
                own || self.ivars().kit.respondsToSelector(selector)
            }

            #[unsafe(method(forwardingTargetForSelector:))]
            fn target(&self, _: Sel) -> *mut AnyObject {
                Retained::as_ptr(&self.ivars().kit).cast_mut().cast()
            }

            /// The red button closes the whole window, pinned tabs included. Command-W comes here too, for one tab.
            #[unsafe(method(closeTabs:))]
            fn close_tabs(&self, _: Option<&AnyObject>) {
                let id = self.ivars().id;
                if window(id).is_some_and(|window| is_red_button_pressed(&window)) {
                    order(id).into_iter().for_each(close);
                } else if self.is_pinned() {
                    NSBeep();
                } else {
                    close(id);
                }
            }

            #[unsafe(method(toggleMute:))]
            fn toggle_mute(&self, _: Option<&AnyObject>) {
                if let Some(tab) = tab(self.ivars().id) {
                    soon(move || {
                        let mut tab = tab;
                        let is_muted = tab.peek().is_muted;
                        tab.write().is_muted = !is_muted;
                    });
                }
            }
        }
    );

    impl TabDelegate {
        fn is_pinned(&self) -> bool {
            tab(self.ivars().id).is_some_and(|tab| tab.peek().is_pinned)
        }

        fn new(
            main_thread: MainThreadMarker,
            id: u32,
            kit: Retained<ProtocolObject<dyn NSWindowDelegate>>,
        ) -> Retained<Self> {
            let this = Self::alloc(main_thread).set_ivars(DelegateIvars { id, kit });
            // SAFETY: init is NSObject's initializer, called once on the allocated object.
            unsafe { msg_send![super(this), init] }
        }
    }

    /// Whether the pointer let go of the red button of `window`, and not a key that AppKit sends through the button.
    fn is_red_button_pressed(window: &NSWindow) -> bool {
        let main_thread = window.mtm();
        let Some((event, button)) = NSApplication::sharedApplication(main_thread)
            .currentEvent()
            .zip(window.standardWindowButton(NSWindowButton::CloseButton))
        else {
            return false;
        };
        let at = button.convertPoint_fromView(event.locationInWindow(), None);
        let (origin, size) = (button.bounds().origin, button.bounds().size);
        event.r#type() == NSEventType::LeftMouseUp
            && event.window(main_thread).as_deref() == Some(window)
            && (origin.x..=origin.x + size.width).contains(&at.x)
            && (origin.y..=origin.y + size.height).contains(&at.y)
    }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements, and the class implements no `Drop`.
        #[unsafe(super(NSObject))]
        #[name = "BKDemoTabWatcher"]
        struct Watcher;

        // Tells when tabs are dragged.
        impl Watcher {
            #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
            fn observe_value(
                &self,
                _: Option<&NSString>,
                _: Option<&AnyObject>,
                _: Option<&AnyObject>,
                _: *mut std::ffi::c_void,
            ) {
                soon(refresh);
            }
        }
    );

    thread_local! {
        static WATCHER: Retained<Watcher> = {
            // SAFETY: init is NSObject's initializer, called once on the allocated object.
            unsafe { msg_send![super(Watcher::alloc().set_ivars(())), init] }
        };
        static WATCHED: RefCell<Vec<Retained<NSWindowTabGroup>>> = const { RefCell::new(Vec::new()) };
    }

    fn watch(groups: Vec<Retained<NSWindowTabGroup>>) {
        WATCHER.with(|watcher| {
            let before = WATCHED.replace(groups.clone());
            for group in before.iter().filter(|group| !groups.contains(group)) {
                // SAFETY: the watcher observes every group in `WATCHED`, for this key path.
                unsafe { group.removeObserver_forKeyPath(watcher, ns_string!("windows")) };
            }
            for group in groups.iter().filter(|group| !before.contains(group)) {
                // SAFETY: the watcher lives as long as the thread, and `WATCHED` keeps the group until it is no longer observed.
                unsafe {
                    group.addObserver_forKeyPath_options_context(
                        watcher,
                        ns_string!("windows"),
                        NSKeyValueObservingOptions::empty(),
                        std::ptr::null_mut(),
                    )
                };
            }
        });
    }

    fn window(id: u32) -> Option<Retained<NSWindow>> {
        OPEN.with_borrow(|all| {
            let open = all.iter().find(|open| open.id == id)?;
            open.native.window.clone()
        })
    }

    /// Puts the demo's delegate before the kit's.
    pub fn take_over(id: u32) {
        let Some((window, kit)) = window(id).and_then(|window| {
            let kit = window.delegate()?;
            Some((window, kit))
        }) else {
            return;
        };
        let delegate = TabDelegate::new(window.mtm(), id, kit);
        window.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        if let Some(button) = window.standardWindowButton(NSWindowButton::CloseButton) {
            // SAFETY: `closeTabs:` is the delegate's own, and `Open` keeps the delegate as long as the window.
            unsafe {
                button.setTarget(Some(&delegate));
                button.setAction(Some(sel!(closeTabs:)));
            }
        }
        OPEN.with_borrow_mut(|all| {
            if let Some(open) = all.iter_mut().find(|open| open.id == id) {
                open.native.delegate = Some(delegate);
            }
        });
    }

    /// Reads the order of the tabs and gives every native tab the look of its model.
    pub fn refresh() {
        let windows: Vec<_> = OPEN.with_borrow(|all| {
            all.iter()
                .filter_map(|open| Some((open.id, open.native.window.clone()?)))
                .collect()
        });
        let id_of = |window: &NSWindow| {
            let found = windows.iter().find(|(_, own)| std::ptr::eq(&**own, window));
            found.map(|(id, _)| *id)
        };
        let mut groups: Vec<Retained<NSWindowTabGroup>> = Vec::new();
        for (_, window) in &windows {
            if let Some(group) = window.tabGroup().filter(|group| !groups.contains(group)) {
                groups.push(group);
            }
        }
        let tabs: Vec<Vec<u32>> = groups
            .iter()
            .map(|group| {
                group
                    .windows()
                    .iter()
                    .filter_map(|window| id_of(&window))
                    .collect()
            })
            .collect();
        watch(groups);
        let mut shown = GROUPS.with(|groups| *groups);
        shown.set_if_modified(tabs);
        for (id, _) in windows {
            update(id);
        }
    }

    /// Mirrors the model in the native tab. macOS forgets the look of a tab when its window joins a group.
    pub fn update(id: u32) {
        let Some((model, window, delegate)) = OPEN.with_borrow(|all| {
            let open = all.iter().find(|open| open.id == id)?;
            let model = open.tab.peek().clone();
            Some((
                model,
                open.native.window.clone()?,
                open.native.delegate.clone()?,
            ))
        }) else {
            return;
        };
        let native = window.tab();
        let hint = format!("{}, with a longer tooltip", model.title);
        native.setToolTip(Some(&NSString::from_str(&hint)));
        native.setAttributedTitle(Some(&title(&model)));
        native.setAccessoryView(accessory(&model, &delegate).as_deref());
    }

    fn symbol(name: &str, label: &str) -> Option<Retained<NSImage>> {
        NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(name),
            Some(&NSString::from_str(label)),
        )
    }

    fn title(tab: &Tab) -> Retained<NSAttributedString> {
        let title = NSMutableAttributedString::new();
        let append = |text: &str| {
            title.appendAttributedString(&NSAttributedString::from_nsstring(&NSString::from_str(
                text,
            )))
        };
        let icon = |name: &str, label: &str, ink: Retained<NSColor>| {
            let look = NSImageSymbolConfiguration::configurationWithPaletteColors(
                &NSArray::from_retained_slice(&[ink]),
            );
            let image = symbol(name, label);
            let image = image.and_then(|image| image.imageWithSymbolConfiguration(&look));
            let attachment = NSTextAttachment::new();
            attachment.setImage(image.as_deref());
            title.appendAttributedString(&NSAttributedString::attributedStringWithAttachment(
                &attachment,
            ));
            append(" ");
        };
        if tab.needs_attention {
            icon(
                "circle.fill",
                "Needs attention",
                NSColor::controlAccentColor(),
            );
        }
        if tab.is_pinned {
            icon("pin.fill", "Pinned", NSColor::labelColor());
        }
        if let Some(name) = tab.symbol {
            icon(name, "", NSColor::labelColor());
        }
        // A pinned tab shows its icon alone, when it has one.
        if !tab.is_pinned || tab.symbol.is_none() {
            append(&tab.title);
        }
        Retained::into_super(title)
    }

    /// The spinner and the sound button inside a native tab.
    fn accessory(tab: &Tab, target: &TabDelegate) -> Option<Retained<NSView>> {
        let main_thread = target.mtm();
        let mut parts: Vec<Retained<NSView>> = Vec::new();
        if tab.is_loading {
            let spinner = NSProgressIndicator::new(main_thread);
            spinner.setStyle(NSProgressIndicatorStyle::Spinning);
            spinner.setControlSize(NSControlSize::Mini);
            spinner.setAccessibilityLabel(Some(ns_string!("Loading")));
            // SAFETY: the sender is optional and unused.
            unsafe { spinner.startAnimation(None) };
            parts.push(Retained::into_super(spinner));
        }
        if tab.has_indicator {
            let (name, label) = match tab.is_muted {
                true => ("speaker.slash.fill", "Unmute Tab"),
                false => ("speaker.wave.2.fill", "Mute Tab"),
            };
            if let Some(image) = symbol(name, label) {
                // SAFETY: `toggleMute:` is the target's own, and `Open` keeps the target as long as the tab.
                let button = unsafe {
                    NSButton::buttonWithImage_target_action(
                        &image,
                        Some(target),
                        Some(sel!(toggleMute:)),
                        main_thread,
                    )
                };
                button.setBordered(false);
                button.setToolTip(Some(&NSString::from_str(label)));
                parts.push(Retained::into_super(Retained::into_super(button)));
            }
        }
        if parts.is_empty() {
            return None;
        }
        let row =
            NSStackView::stackViewWithViews(&NSArray::from_retained_slice(&parts), main_thread);
        row.setSpacing(4.0);
        Some(Retained::into_super(row))
    }

    /// Moves the tab to `place` among its window's tabs and brings it to the front.
    pub fn move_to(id: u32, place: usize) {
        if let Some(window) = window(id)
            && let Some(group) = window.tabGroup()
            && order(id).len() > 1
        {
            group.removeWindow(&window);
            group.insertWindow_atIndex(&window, place as isize);
            window.makeKeyAndOrderFront(None);
        }
        refresh();
    }

    pub fn move_to_new_window(id: u32) {
        if let Some(window) = window(id) {
            window.moveTabToNewWindow(None);
        }
        refresh();
    }

    pub fn show_overview(id: u32) {
        if let Some(window) = window(id) {
            window.toggleTabOverview(None);
        }
    }
}

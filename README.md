# Demos

Two apps with the same pages, made to be put side by side:

| App | Written in | Runs on | Role |
|---|---|---|---|
| [Swift Demo](swift-demo) | Swift, with SwiftUI, and AppKit where SwiftUI has nothing | macOS 26 or later | The reference: what the native elements of macOS look like and how they behave |
| [BK-Demo](bk-demo) | Rust, with [BarrierKit](https://github.com/ES-MRT/barrierkit) | macOS and Linux, where its desktop is [Malaysia](https://github.com/ES-MRT/malaysia) | The copy: the same app, built again from zero with the kit |

## The goal

BK-Demo aims to be Swift Demo in every respect, on macOS and on Malaysia: the same pages, texts, layout, colors,
timing, controls, gestures and keys. Swift Demo is always the reference. It only runs on macOS, so BK-Demo on Malaysia
is compared with Swift Demo on a Mac.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Boxed Lists in Swift Demo](docs/shots/swift/boxedLists.png) | ![Boxed Lists in BK-Demo on macOS](docs/shots/bk/boxedLists.png) | ![Boxed Lists in BK-Demo on Malaysia](docs/shots/malaysia/boxedLists.png) |
| ![Foil Card in Swift Demo](docs/shots/swift/foilCard.jpg) | ![Foil Card in BK-Demo on macOS](docs/shots/bk/foilCard.jpg) | ![Foil Card in BK-Demo on Malaysia](docs/shots/malaysia/foilCard.jpg) |

### On Linux, this look needs Malaysia

![BK-Demo on Malaysia's desktop](docs/shots/malaysia/desktop.jpg)

The captures of Linux look like this because BK-Demo is running on
[Malaysia](https://github.com/ES-MRT/malaysia). BK-Demo does not draw the blur or the glass. Malaysia's compositor draws
them, when the app asks for them with Malaysia's own Wayland protocols.

On another desktop, such as GNOME, KDE Plasma or sway, BK-Demo opens but looks incomplete. If the desktop does not
implement those protocols, there is no blur or glass, and flat colors take their place.
[Outside Malaysia](docs/PAGES.md#outside-malaysia) shows both side by side and lists what is missing.

A difference between the two is one of these:

- **Something to fix**, in BK-Demo or in BarrierKit. What the kit lacked was first built in BK-Demo, compared with
  SwiftUI and then moved into the kit.
- **A limit of the system**, listed in [What differs on Malaysia](docs/PAGES.md#what-differs-on-malaysia).
- **A name**. Every page ends with the elements it is made of: SwiftUI's in one app, the kit's in the other.

Swift Demo itself covers the ground of
[Adwaita Demo](https://github.com/ES-MRT/libadwaita/tree/main/demo), the tour of GNOME's
[libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/), and adds twelve pages of ideas and a mini app.
The code, texts and icons of both apps are original.

## What is inside

Both apps have the same 34 pages in the same order. [The pages](docs/PAGES.md) explains each one with captures of both apps,
the elements it uses and their documentation.

| Section | Pages |
|---|---|
| (no title) | [Welcome](docs/PAGES.md#welcome) |
| [Navigation](docs/PAGES.md#navigation) | [Navigation View](docs/PAGES.md#navigation-view), [Split Views](docs/PAGES.md#split-views), [View Switcher](docs/PAGES.md#view-switcher), [Tab View](docs/PAGES.md#tab-view), [Bottom Sheet](docs/PAGES.md#bottom-sheet), [Carousel](docs/PAGES.md#carousel) |
| [Controls](docs/PAGES.md#controls) | [Boxed Lists](docs/PAGES.md#boxed-lists), [Toggle Groups](docs/PAGES.md#toggle-groups), [Buttons](docs/PAGES.md#buttons) |
| [Display](docs/PAGES.md#display) | [Banner](docs/PAGES.md#banner), [Toasts](docs/PAGES.md#toasts), [Spinner](docs/PAGES.md#spinner), [Avatar](docs/PAGES.md#avatar) |
| [Dialogs](docs/PAGES.md#dialogs) | [Alert Dialog](docs/PAGES.md#alert-dialog), [About Dialog](docs/PAGES.md#about-dialog) |
| [Layout](docs/PAGES.md#layout) | [Clamp](docs/PAGES.md#clamp), [Wrap Box](docs/PAGES.md#wrap-box), [Multi-Layout View](docs/PAGES.md#multi-layout-view) |
| [Miscellaneous](docs/PAGES.md#miscellaneous) | [Style Classes](docs/PAGES.md#style-classes), [Animations](docs/PAGES.md#animations) |
| [Color and Light](docs/PAGES.md#color-and-light) | [Living Gradient](docs/PAGES.md#living-gradient), [Light Table](docs/PAGES.md#light-table), [Foil Card](docs/PAGES.md#foil-card), [Dithered Globe](docs/PAGES.md#dithered-globe) |
| [Matter](docs/PAGES.md#matter) | [Fluid Ink](docs/PAGES.md#fluid-ink), [Dust](docs/PAGES.md#dust), [Sticker Peel](docs/PAGES.md#sticker-peel), [Particle Life](docs/PAGES.md#particle-life), [Liquid Swipe](docs/PAGES.md#liquid-swipe) |
| [Type](docs/PAGES.md#type) | [Text Flow](docs/PAGES.md#text-flow), [Flap Board](docs/PAGES.md#flap-board), [Magnetic Type](docs/PAGES.md#magnetic-type) |
| [Mini Apps](docs/PAGES.md#mini-apps) | [Messages](docs/PAGES.md#messages) |

## Build and compare

BK-Demo builds against a checkout of BarrierKit next to this repository:

```sh
git clone https://github.com/ES-MRT/demos.git
git clone https://github.com/ES-MRT/barrierkit.git
```

On macOS, build both apps and open the same page in each:

```sh
cd demos
swift-demo/build.sh
bk-demo/build.sh
open "swift-demo/build/Swift Demo.app" --args -page boxedLists -appearance dark
open "bk-demo/build/BK Demo.app" --args -page boxedLists -appearance dark
```

On Linux, only BK-Demo builds. `nix develop ../../barrierkit` gives the system libraries the kit needs:

```sh
cd demos/bk-demo
cargo run --release -- -page boxedLists
```

Both apps take the same [launch arguments](docs/PAGES.md#launch-arguments). What each one needs, its tests and its
folders are in [swift-demo/README.md](swift-demo/README.md) and [bk-demo/README.md](bk-demo/README.md).

## Documentation

| Document | What it says |
|---|---|
| [docs/PAGES.md](docs/PAGES.md) | Each page explained, with captures, its elements in both apps, and what differs on Malaysia |
| [swift-demo/docs/MAPPING.md](swift-demo/docs/MAPPING.md) | Each libadwaita element, its macOS element and Apple's page for it |
| [swift-demo/docs/INVENTORY.md](swift-demo/docs/INVENTORY.md) | Every feature of Adwaita Demo and how Swift Demo covers it |
| [swift-demo/docs/ideas](swift-demo/docs/ideas) | The technique of each page of ideas, with its sources |
| [bk-demo/docs/BUILDER.md](bk-demo/docs/BUILDER.md) | Rules to add or change a page of BK-Demo |
| [BarrierKit's guide](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/README.md) and [glossary](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/20-glossary.md) | The kit, and the SwiftUI and AppKit name of each element |
| [SwiftUI](https://developer.apple.com/documentation/swiftui), [AppKit](https://developer.apple.com/documentation/appkit) and the [Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/) | Apple's documentation, the reference for looks and behavior |

`swift-demo` and `bk-demo` were two repositories until 2026-12-25; their history is part of this one.

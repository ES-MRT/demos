# Swift Demo

A tour of the native elements of macOS, written in SwiftUI, with AppKit only where SwiftUI has nothing. It covers the
same ground as Adwaita Demo, page by page, to compare both toolkits. The code, texts and icon are original.

It is the reference for [BK-Demo](../bk-demo), the same app built with BarrierKit.

Every page ends with the elements it is made of and what macOS does not have.

## Build and Run

Needs Xcode 27 or later, and nothing else. The app runs on macOS 26 or later; so far it was only tried on macOS 27.3.

```sh
./build.sh
open "build/Swift Demo.app"
```

`build.sh` makes a release build and signs it ad hoc, for this Mac only. Everything it writes stays in `.build` and `build`.

Open a page or a demo window directly, in light or dark:

```sh
open "build/Swift Demo.app" --args -page boxedLists -appearance dark
open "build/Swift Demo.app" --args -window styleClasses
```

The names are the cases of `DemoPage` and `DemoWindow` in `Sources/SwiftDemo/DemoPage.swift`.

## Test

```sh
swift test --cache-path .build/cache
```

## Layout

- [`../docs/PAGES.md`](../docs/PAGES.md): what each page shows and its elements, in both apps
- `Sources/SwiftDemo`: the app, the shared page layout, toasts and the tab windows
- `Sources/SwiftDemo/Pages`: one file per page
- `Sources/SwiftDemo/Messages`: the Messages mini app; `-window messages -play slam` plays an effect after launch
- `docs/INVENTORY.md`: every feature of Adwaita Demo and how it is covered here
- `docs/MAPPING.md`: each Adwaita element, its macOS element and Apple's documentation for it
- `tools/make-icon.swift`: draws the app icon

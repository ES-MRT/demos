# BK-Demo

[Swift Demo](../swift-demo) built again from zero in Rust with [BarrierKit](https://github.com/ES-MRT/barrierkit): the same 34
pages, demo windows, texts and shaders, and Messages, a mini app of bubbles, reactions and effects, to put both apps
side by side. The code, texts and icon are original.

What the demo needed and the kit lacked was first built here, compared with SwiftUI, and then moved into the kit:
shader passes, springs, keyframes and phases, canvas text, system symbols by name, `NumberField`, `PageView`,
`BottomSheet`, `Banner`, toasts and `FlowLayout`.

Every page ends with the elements it is made of and what the kit does not have. The pages of ideas explain their
technique under How It Works.

## Build and Run

Needs Rust and a checkout of BarrierKit next to this repository (see `.cargo/config.toml`).

```sh
./build.sh
open "build/BK Demo.app"
```

Open a page, a demo window or an explanation directly, in light or dark. The names are the ones of the Swift demo:

```sh
open "build/BK Demo.app" --args -page fluidInk -appearance dark -study YES
open "build/BK Demo.app" --args -window styleClasses
```

On Linux the glass and the blur come from the desktop: [Malaysia](https://github.com/ES-MRT/malaysia) draws them. On any
desktop without Malaysia's protocols the app opens with flat colors in their place; see
[Outside Malaysia](../docs/PAGES.md#outside-malaysia).

On Linux, `cargo build --release` is enough; light or dark is the choice of the desktop there. For the name and icon in a dock, copy `data/local.bk-demo.desktop` to
`~/.local/share/applications` and `data/local.bk-demo.png` to `~/.local/share/icons/hicolor/512x512/apps`.

## Test

```sh
cargo test
tools/pair.sh fluidInk buttons   # build/shots/pair.png: the Swift demo on the left, this one on the right
```

`tools/pair.sh` needs captures of the Swift demo in `build/ref` and the helpers `winid` and `sheet` in `build/tools`, which are not in
the repository.

## Layout

- [`../docs/PAGES.md`](../docs/PAGES.md): what each page shows, its elements and what differs on Linux
- `src/layout.rs`, `src/page.rs`: what every page shares, and the list of pages
- `src/pages`, `src/ideas`: one file per page
- `src/messages`: the mini app; `-play slam` and other names play a moment of it at launch
- `docs/BUILDER.md`: rules to add or change a page

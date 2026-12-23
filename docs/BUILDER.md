# Rules for builders of BK-Demo

BK-Demo is the Swift demo (`/Volumes/Ext-SSD/Dev/src/swift-demo`) built again from zero in Rust with BarrierKit
(`/Volumes/Ext-SSD/Dev/src/barrierkit`, read only). The owner puts both apps side by side: a page has to look, move and
answer the same: same layout to the pixel or two, same texts, colours, timing, controls and gestures.

## Before writing
- Read `src/{layout,gpu,page,symbols/mod,toasts,launch,main_window}.rs`, then the Swift files of your pages in full.
- Kit guide: `barrierkit/.claude/skills/barrierkit-app/SKILL.md`, `docs/barrierkit/*.md`, `crates/bk/examples/*.rs`. The
  source of the kit is the last word: `crates/bk/src`. Freya: `~/.cargo/registry/src/*/freya-core-0.5.4`; Skia:
  `freya-skia-safe-0.104.0` (crate name `skia_safe` here).

## What to use
- A kit element where there is one, restyled with `.style(..)` when it differs from SwiftUI's. What the kit lacks is
  written here, in the page's file (or `src/<topic>.rs` when two of your pages need it), clean enough to be moved into
  the kit later: small public API with SwiftUI's name, no page logic inside.
- `SystemImage::new("sf.symbol.name")` for symbols; `form_page`, `StatusPage`, `run_demo_button` for classic pages;
  `IdeaPage` + `Stage` + `Drawing` for ideas; `use_toasts()` for toasts.
- An `IdeaPage` stage: keep the scene with `use_scene`, change it with `scene.borrow_mut()` from event handlers and
  controls (never hold a borrow over a kit call), draw it with `Stage::new(scene).paused(..)`. A view that renders again
  makes the stage draw once even when paused. `Drawing::draw` gets `context.{canvas,width,height,scale}` in points.
  Import `crate::gpu::{Program, Stage, Texture, ...}` by name: a glob clashes with `bk::prelude`.
- Shaders are SkSL (`Program::new`, one `half4 main(float2 p)`): no bitwise ints, no arrays indexed by a variable in
  children, loops need constant bounds (break early inside), no textureSample: `child.eval(pixels)`. `half` is 16 bit:
  use `float` in simulations. A colour returned is premultiplied and is NOT converted: write the sRGB value to see.
  What Metal did in a compute kernel is a pass over a `Texture` (`RGBAF16`, or two textures for more state); 40 passes
  over 640x480 a frame cost little. Many particles: state in `Texture`s and drawn with one `draw_vertices`/`draw_atlas`/
  Skia `Mesh`, or simulated on the CPU (threads, grid) when that keeps 60 fps in a release build. Unbounded data
  (positions) fits F16 only to about 3 digits: use `ColorType::RGBAF32` if it matters.
- Never recreate textures each frame; build `Program`s once. A failed program or texture draws a plain background, never
  a panic. No `unwrap` outside tests except on constant shader sources that a test compiles.

## Rules
- Work only in your own copy of the project (your brief gives the folder) and only in the files your brief gives. A
  change you need in a shared file: make it in your copy if you cannot go on without it and report the exact diff.
- Same texts as the Swift page. But where a text names Swift, macOS or Apple types as what the page is made of
  (`elements`, notes, study steps), say what is true here: the kit's or this app's types, SkSL instead of Metal.
- Original code: no translation of third-party code, no new dependencies, no network, no downloads.
- Smallest code that fully does the job. Doc comments on public items; other comments only for a why. `cargo fmt`,
  zero warnings, no em dashes. Pure logic gets a small unit test in the same file; a shader gets a test that compiles it.
- Accessibility: `a11y_role`/`a11y_alt` on custom controls and stages, keyboard use wherever the Swift page has it,
  `*use_reduced_motion().read()` stops idle motion as in Swift.
- No real side effects: no printing, mail, system settings, other apps.

## Building and looking
- `cargo build 2>&1 | grep -E '^(error|warning)' -A9`. Other builders share the machine: one build at a time, never
  `cargo clean`, no `--release` unless you measure speed. `cargo test <module>` for your tests.
- `tools/pair.sh <page>...` makes `build/shots/pair.png`: Swift left, yours right, light then dark. Read it, fix what
  differs, repeat. Captures in `build/ref/` are the Swift ones at 1000x720. `tools/windows.sh <name> -page <page>
  -window <demo>` captures every window. `NAME=x tools/shot.sh <page> light 6` waits longer. For detail crop with sips
  or measure pixels with python (no PIL here) or Skia.
- The windows appear on the owner's screen for some seconds: capture only when there is something to check. Never click,
  type or move the mouse on the Mac, never open other apps, stop only processes you started. The Swift window may be
  active in one capture and inactive in the other (grey accents): that is not a difference.
- What a still cannot show (drags, hovers, animations): check with a test that drives the scene's functions, or draw the
  scene to a raster surface at chosen times and Read the PNG (`skia_safe::surfaces::raster_n32_premul`).
- Do not run git. Scratch goes in `build/`.

## Final report
Under 300 words: files changed; what is identical, what still differs from Swift and why; pieces worth moving into the
kit (type, file); shared changes wanted (diff); what you did not check.

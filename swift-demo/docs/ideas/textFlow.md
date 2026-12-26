# Text Flow (`textFlow`)

## What is special
A magazine page whose text is set again on every frame. Lamps drift through it, and each line continues on the far side of a lamp. CSS Shapes needs a float and wraps on one side only, so on the web this looked impossible at 60 fps.

## How the original does it
Cheng Lou, [Pretext](https://github.com/chenglou/pretext).

1. **Prepare once.** `prepareWithSegments()` in [src/layout.ts](https://github.com/chenglou/pretext/blob/main/src/layout.ts) splits the text into segments and measures them with the canvas `measureText`. The result does not depend on a width.
2. **One line at a time.** `layoutNextLine(prepared, maxWidth, start)` returns the longest line that fits and a cursor (segment and grapheme) for the next one. The width may differ on every call. It is arithmetic over cached widths and never asks the DOM.
3. **What a circle blocks.** `circleIntervalForBand()` in [editorial-engine.ts](https://github.com/chenglou/pretext/blob/main/pages/demos/editorial-engine.ts) takes a line as a band. It finds the vertical distance from the centre to the band and gets half the chord from Pythagoras.
4. **What is left.** `carveTextLineSlots()` in [wrap-geometry.ts](https://github.com/chenglou/pretext/blob/main/pages/demos/wrap-geometry.ts) subtracts the blocked intervals and drops slivers.
5. **Fill the column.** `layoutColumn()` walks down the bands and gives every slot a line. Its cursor continues in the next column. Drop cap and pull quotes are rectangles.
6. **Headline.** `fitHeadline()` searches for the largest size at which no word breaks, and remembers it.
7. **Write little.** `projectTextProjection()` touches only the lines that changed.

[dynamic-layout.ts](https://github.com/chenglou/pretext/blob/main/pages/demos/dynamic-layout.ts) does the same around rotated logos, using their outlines (`getPolygonIntervalForBand`). [somnai-dreams/pretext-demos](https://github.com/somnai-dreams/pretext-demos) takes the measured widths further, for example into smoke made of letters (`fluid-smoke.js`).

What readers said on Hacker News ([library](https://news.ycombinator.com/item?id=47556290), [this demo](https://news.ycombinator.com/item?id=47551254)): it is hard to read while it moves, each orb had to be stopped by itself, and the end was cut off on phones. Hence the Hold Still button here.

## The native version
- `ShapedText` shapes each paragraph once as a `CTLine` and keeps glyphs, positions and break places. Hyphens come from `CFStringGetHyphenationLocationBeforeIndex`.
- `nextLine` is a binary search over the break places. `RoundObstacle.blocks` and `freeIntervals` do steps 3 and 4.
- Lines are justified up to a limit, which the original does not do.
- All body glyphs are drawn with a single `CTFontDrawGlyphs` call in a SwiftUI `Canvas`.
- VoiceOver gets the story as normal text through `accessibilityRepresentation`.

### Why not NSTextContainer
`exclusionPaths` also wraps text on both sides of a shape. It suits an editor: selection and other scripts come for free. But a changed path invalidates the layout, and TextKit builds line fragments and attributes again. Here the whole page is a few array lookups per line. The page shows the measured time.

## Limits
- One font, left to right, no font fallback. Other scripts need a `CTLine` per line.
- A short page with one column leaves out the pull quote.
- The text cannot be selected, and very large windows show the story more than once.
- Core Graphics draws the glyphs on the CPU. For several thousand moving glyphs, a glyph atlas in Metal would be next.

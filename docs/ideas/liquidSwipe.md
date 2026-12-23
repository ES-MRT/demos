# Liquid Swipe

Full pages that pour over each other. You pull a drop out of the edge, it grows into a wave and swallows the page.

## How the originals do it

**liquid-swipe** (Cuberto, MIT, 2019), https://github.com/Cuberto/liquid-swipe
1. `Classes/WaveLayer.swift` is a `CAShapeLayer` used as the mask of the page. Four numbers describe it: `waveCenterY`, `waveHorRadius`, `waveVertRadius`, `sideWidth`.
2. `updatePath()` draws the bulge with a chain of Bezier curves whose constants came from the design file.
3. `Classes/LiquidSwipeContainerController.swift` has two edge gestures. `animate(view:forProgress:waveCenterY:)` turns one progress value into the four numbers.
4. A `POPCustomAnimation` runs every frame. The wave's center follows the finger at no more than 2000 points a second, which gives it weight.
5. Cuberto on the design, with the spring settings found by trying: https://cuberto.com/blog/liquid-swipe-animation-in-after-effects/

**LiquidSwipe** (Exyte, MIT), https://github.com/exyte/LiquidSwipe
1. `WaveView.swift` is a SwiftUI `Shape`. `animatableData` is the pair (center, progress), so SwiftUI makes all frames between two states.
2. `SliderData.swift` holds the formulas: `waveLedgeX` (the straight part, late), `waveHorizontalRadius` (grows until 40 percent, then a damped cosine), `waveVerticalRadius`.
3. `LiquidSwipeView.swift` shows a left and a right wave filled with plain color. After a swipe it changes the page and slides both waves in again with `sliderOffset`.

**A rebuild for the web**, step by step: https://lexanth.github.io/blog/liquid-swipe

## The native version

File: `Ideas/LiquidSwipePage.swift`.

1. `Wave` turns the progress into `ledge`, `reach` and `spread`. The outline is one formula, a sharpened cosine bell, sampled at 91 points. There are no constants from a drawing.
2. `WaveShape` animates (progress, center) and works for both sides. As a `mask` it reveals a real page and not only a color.
3. A second, slightly longer wave in a light color runs ahead and looks like the bright rim of the liquid.
4. While you drag, `Wave.progress(reaching:width:)` finds the progress whose tip is under the pointer, so the drop never slips away from it.
5. On release the drag's velocity decides whether the page turns and becomes the spring's initial velocity.
6. `TimelineView` passes a phase for the breathing at rest. It fades as soon as the wave moves.
7. After the turn both waves start at -1, behind the edge, and spring in.
8. `Place.Scenery` draws the four scenes with `Canvas`: dunes, tide, grove, orbit.

**Same:** one progress for everything, late ledge, damped swing at the end, two sides.
**Different:** masks whole pages, exact pointer tracking, velocity, breathing, arrow keys, and pages that go around.

## Limits

- The bulge is one drop; it cannot split or drip.
- A key press during a turn is ignored, it is not queued.
- With Reduce Motion the pages change without the wave's run; dragging still shows it.

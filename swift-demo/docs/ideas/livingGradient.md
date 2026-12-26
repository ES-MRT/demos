# Living Gradient

A sheet of colour that drifts by itself and leans away from the pointer, or towards it.

## What is special
Most animated gradients are blurred blobs. Here the colours hang on a mesh, so they stretch like cloth, and Show Mesh reveals it. The colours never pass through grey.

## How the originals do it
[ArthurGuibert/SwiftUI-MulticolorGradient](https://github.com/ArthurGuibert/SwiftUI-MulticolorGradient): `Shaders/MulticolorGradientShader.metal` gives every pixel a mix of up to 8 coloured points, each weighted by `1 / (bias + distance ^ power)`. A hash moves the sampling place a little, which hides bands. `MirrorAnimation.swift` reads SwiftUI's animation with Mirror to follow it.

[Lakr233/ColorfulX](https://github.com/Lakr233/ColorfulX) grew from it. `MetalProgram.swift` holds the same formula as a string and mixes in Lab before it converts to RGB. `AnimatedMulticolorGradientView+Speckle.swift` gives each point ("speckle") a spring for its place and one for its colour change; `setColors` starts a change from the colour that is visible now. `SpeckleAnimationRandomDirector.swift` picks a new random target when a point gets near the old one.

[Paper Shaders, `mesh-gradient.ts`](https://github.com/paper-design/shaders/blob/main/packages/shaders/src/shaders/mesh-gradient.ts): `getPosition` moves each spot on sine waves of different lengths, two rounds of sine distortion and a swirl bend the space, and weights fall with distance ^ 3.5. Grain exists twice: `u_grainMixer` roughens the edges between colours, `u_grainOverlay` lies on top.

Reading: [A Perceptual Color Space for Image Processing](https://bottosson.github.io/posts/oklab/) by Björn Ottosson, and [mesh gradients in SwiftUI](https://www.donnywals.com/getting-started-with-mesh-gradients-on-ios-18/) by Donny Wals on points, rims and gaps.

## The native version (`LivingGradientPage.swift`)
1. `MeshGradient` with 5 by 4 points draws it all; there is no shader. `colorSpace: .perceptual` mixes the patches.
2. `LivingMesh.goal` gives each point its home, a drift on two sines, and a lean of `x + k x exp(-x^2)`. With k between -1 and 2.2 this always rises, so points cannot pass each other. The page uses 0.8 and -0.6.
3. Each point has a slightly different spring, moved in steps of at most 1/120 s, so the motion does not depend on the frame rate.
4. Handles are computed from the neighbours (Catmull-Rom) and passed as `BezierPoint`. Show Mesh draws the same handles, so its lines are the real borders of the patches.
5. `OklabColor` mixes by lightness, chroma and hue, the short way around. A new palette spreads from the pointer: far points start later.
6. Grain is one noise tile in overlay mode that jumps 12 times a second.

From the originals: springs and the change from the visible colour (ColorfulX), waves that do not line up and the grain (Paper).
Different: a mesh instead of distance weights. Weights can place colours anywhere; a mesh keeps order, but follows the pointer like a material.

## Limits
- The mesh cannot take big moves: points keep to their part of the sheet, and those on the rim only slide along it.
- Some colours are wider than sRGB. A plain sRGB display clips them slightly.
- Hue-based mixing can pass through a third colour between far palettes. That is the price of never turning grey.
- With Reduce Motion the drift and the moving grain stop; the lean stays, as an answer to the pointer.

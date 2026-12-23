# Dust (`dust`)

## What is special
Deleting a message is an everyday action, and here it has weight. The real bubble, with its text and picture, falls apart into fine dust that the wind takes away. It is brief, it never blocks the next click, and Undo plays it backwards.

## How the original does it
Telegram for iOS ([DustEffect](https://github.com/TelegramMessenger/Telegram-iOS/tree/master/submodules/TelegramUI/Components/DustEffect), GPL). Read for its ideas only, no code was taken.

1. `DustEffectLayer.addItem(frame:image:)` gets a snapshot of the bubble and its place, and turns the image into a texture. One layer serves all bubbles.
2. `update(context:)` makes one particle for every point of the bubble in a buffer. `dustEffectInitializeParticle` gives each a random direction and a lifetime taken from noise, so patches go out together.
3. `updateItems(deltaTime:)` moves a phase forward. In `dustEffectUpdateParticle` a release position (mostly x, some noise, some chance) is compared with it, so the message comes loose from left to right along a ragged edge.
4. `DustFluidSimulation` is a small fluid solver on a coarse grid, the same method as on the Fluid Ink page. `dissolveSplats` stirs it where grains break loose. The grains follow a stream function, so the air never heaps them up.
5. `dustEffectVertex` draws one quad per grain. A resting grain is exactly its square of the picture, so nothing shows the swap. In flight it gets round, shrinks to one pixel and glitters.
6. When the last item is over, `becameEmpty` lets the app remove the layer.

## Other ways to do it
- [Adding Particle Effects to DOM Elements with Canvas](https://css-tricks.com/adding-particle-effects-to-dom-elements-with-canvas/) on CSS-Tricks: take a picture of a page element with html2canvas, read its colours, hide the element, and draw particles in its place.
- [Red Stapler's tutorial](https://redstapler.co/thanos-snap-effect-javascript-tutorial/): spread the pixels over a few dozen layers and move, turn and blur whole layers with CSS. Far less work for the machine, but less fine.
- The two Habr articles first suggested for this page (847236 and 1004752) are about Telegram's spoiler effect and its profile picture, not about the dust.

## The native version
`Sources/SwiftDemo/Ideas/DustScene.swift` and `DustPage.swift`.

Same: a picture of the real bubble, one overlay for all, a resting state that cannot be told from the bubble, a ragged front, noise-based lifetimes, air without heaps.

Different:
- `ImageRenderer` draws the bubble from SwiftUI. The grains are Metal points of one pixel, at most 250,000 a bubble.
- There is no particle buffer and no compute pass. The vertex shader walks nine short steps from the grain's home to its place at time t. The position depends only on t, so the frame rate does not matter and time can run backwards.
- Undo and Restore All use that: the dust comes back and settles as the message, at the place the list has made for it. An Undo during the flight turns the same cloud around.
- The air is the curl of noise, not a simulation.
- The wind blows towards the free side of the chat, and the bubble comes loose from that end.
- The real bubble disappears 60 ms after its double is there, so there is no flicker.

## Limits
- The dust stays where it is on the stage when you scroll during the 3.3 s.
- `ImageRenderer` cannot draw materials or AppKit views, so bubbles use plain fills.
- The grains do not stir the air and clouds do not affect each other.
- With Reduce Motion messages only fade.

# Sticker Peel

Die-cut stickers on a laptop lid. You peel one from the edge you grab, it rolls up and shows its white back, lets go,
swings from your hand and is pressed down where you drop it.

## How the originals do it

**sticker-peel-demo** (Elisha Coad, MIT), https://github.com/elishacoad/sticker-peel-demo
1. `src/Sticker.tsx` stacks two copies of the picture. `sticker-main` is cut by a `clip-path`; `flap` holds the white back, mirrored. Moving the cut and the flap together looks like a flat fold.
2. `src/usePeelOffset.ts` projects every opaque pixel on the peel direction and keeps the smallest value, so the peel begins at the real outline and not at the edge of the box.
3. `src/useOutlinedImage.ts` makes the white border: an SVG `feMorphology` dilate, a small blur and a steep alpha curve, baked once into a bitmap because it is too slow for each frame.
4. `src/useAlphaMap.ts` and `src/pointerHitTest.ts` test the pointer against the picture's alpha, with one shared listener. While a sticker is lifted the others are skipped.
5. `curl-shadow` blurs and moves the flap's shape. The tilt from dragging adds up and stays after release.

**CapWords** (Apple Design Award 2025), https://developer.apple.com/articles/capwords
- Apple's article tells where the peel comes from (a child who sticks stickers everywhere) and how the pictures are cut out with VisionKit. It does not explain the curl's code.

**Page curl**, https://ggcrunchy.github.io/projects/GeometryArticles/PageCurl.html and the thread where it began,
https://forums.solar2d.com/t/page-curl-effect-using-graphics-2-0-and-shaders/335388
- A curling page looks like a cylinder, and past half a turn the paper is flat again. That leaves four cases: flat, lower curl, upper curl, leveled out.

## The native version

Files: `Ideas/StickerPeelPage.swift`, `Ideas/StickerPeelScene.swift`.

1. `StickerArt` draws the pictures in SwiftUI. `dieCut` puts 32 white copies in a circle behind each one.
2. `Curl` is the cylinder: a fold line and a radius along the peel direction. `raisedSource(at:)` answers which part of the sheet is above a given spot. The shader function `raised` has the same rule.
3. The fragment shader `sticker` draws, from below: shadow on the lid, flat part, part bending up, white back. Light depends on the angle around the cylinder.
4. Shadows are the bent shape itself, moved and blurred with 12 taps on small copies of the texture.
5. `Curl.fold(bringing:to:radius:)` places the fold so that the grabbed part stays under the pointer: half the distance, plus half of the cylinder's arc.
6. `Silhouette` holds the alpha grid for hit testing (flap included) and finds the outline's first point along any direction.
7. Past 60 percent the grip changes from `peeling` to `held`. Springs carry position, angle, height and scale; landing starts a ring of light and a small bounce.

**Same:** alpha hit test, outline start, baked border, separate flap shadow, tilt that stays.
**Different:** a real curve instead of a flat fold, any peel direction instead of a fixed one, glue that holds until a limit.

## Limits

- One cylinder per sticker: no cone, so a corner does not curl tighter than the rest, and no wrinkles.
- Seen exactly from above. The flap's height shows only in light and shadow.
- A flap does not bend over a neighboring sticker, only over the lid.

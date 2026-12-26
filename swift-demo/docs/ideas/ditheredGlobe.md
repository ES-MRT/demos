# Dithered Globe

A ringed world drawn with two inks, whose dots stay on the ground while it turns.

## What is special
One-bit pictures are easy when still. In motion a pattern fixed to the screen makes each dot flicker as brightness slides under it. Lucas Pope met this in Return of the Obra Dinn and fixed the pattern to a sphere around the camera instead. The page lets you switch between both and see it.

## How the originals do it
Pope described it in his TIGSource devlog (topic 40832). The forum answers automated readers with a bot check, so it was NOT read for this page. These accounts of it were:
- [Alan Zucconi, Shader Showcase](https://www.alanzucconi.com/?p=10365): the pattern is remapped to a sphere for steadiness between frames, and blue noise replaced Bayer because it survives scaling and video compression. Links to the forum posts.
- [Daniel Ilett, Obra Dithering](https://danielilett.com/2020-02-26-tut3-9-obra-dithering/): compares brightness with a tiled noise texture (`_NoiseTex`), and shifts its coordinates by the camera's yaw and pitch divided by the field of view. He says that this stops short of the real sphere. The picture is scaled up, dithered at half size, and scaled back.

[niccolofanton/dithering-shader](https://github.com/niccolofanton/dithering-shader), `src/dithering-shader/DitheringShader.ts`: `getValue` is a 4 by 4 Bayer matrix written as nested ifs on the screen position; the scene is pixelated first. Pinned to the screen.
[paper-design/shaders](https://github.com/paper-design/shaders/blob/main/packages/shaders/src/shaders/dithering.ts), `dithering.ts`: 2, 4 and 8 cell Bayer tables (`getBayerValue`), two colours, and a value that is computed at the centre of each large pixel (`canvasPixelizedUV`), so edges are square too.
[runevision/Dither3D](https://github.com/runevision/Dither3D) by Rune Skovbo Johansen goes furthest: dots stay on surfaces and keep their size on screen, because a Bayer pattern contains itself at half the scale, so dots can be added or removed as it grows.

## The native version (`DitheredGlobeScene.swift`, `DitheredGlobePage.swift`)
1. `world` runs on a small grid. It marches down to the ground (`ground`, layered noise), and adds slopes, sea glint, surf, polar caps, towns at night, a ring and a cratered moon with shadows.
2. The brightness is compared with a threshold: `bayer` builds the 8 by 8 matrix from the bits of the cell, `blue` is a 64 by 64 tile made at launch.
3. `cubeCell` pins it: the direction from the globe's centre, in the globe's own frame, falls on one of six cube sides, and a tangent keeps the cells even. The ring uses its own plane, the moon its own cube.
4. Near the limb the cells double, an idea from Dither3D reduced to two sizes.
5. `inks` enlarges the bits without smoothing.

Blue noise comes from Robert Ulichney's void and cluster method (`BlueNoise.ranks`): remove the dot in the tightest cluster, add one in the largest void, and number the order.
Different from Obra Dinn: the pattern is fixed to the turning object, not to a sphere around the camera, because here the object moves and the camera does not.
In light mode the sky is paper, and stars, glow and outline are ink.

## Limits
- Where cells double there is a faint border, and cube edges cut the blue noise tile.
- Cells turned against the pixel grid have uneven edges. Twice the resolution hides most of it.
- The sky stays pinned to the screen, since it does not move.
- Dots still change at the border of night, as brightness really changes there.

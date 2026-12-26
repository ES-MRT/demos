# Light Table

Paint lamps and walls; light, soft shadows and bounces follow at once, without noise and without waiting.

## What is special
Global illumination usually fires random rays and hides the noise with many frames. Radiance Cascades, by Alexander Sannikov (used in Path of Exile 2), needs no randomness. Its cost does not depend on how many lamps there are.
The idea is the penumbra condition: near an occluder light changes fast from place to place but few directions matter; far from it many directions matter but neighbours see almost the same. So near light is stored densely in space and coarsely in angle, and far light the other way round.

## How the originals do it
[Yaazarai/GMShaders-Radiance-Cascades](https://github.com/Yaazarai/GMShaders-Radiance-Cascades), folder `RadianceCascades-Optimized/shaders`:
1. `Shd_SeedJumpFlood` stores its own position in every solid pixel, `Shd_JumpFlood` spreads the nearest position in 9 taps with halving jumps, `Shd_DistanceField` turns it into a distance.
2. `Obj_RadianceCascades/Create_0.gml` picks the number of cascades from the diagonal and rounds the size up to whole blocks. Without that rounding the merge drifts.
3. `Shd_RadianceCascades_Final` does ray marching and merging in one pass. Rays of one direction sit together in a tile, and 4 rays are averaged before they are stored ("pre-averaging").
4. `Shd_RadianceCascades_BilinearFix` casts each ray 4 times, towards the start of the ray of each of the 4 surrounding probes above (`getBilinearProbes`, `mergeNearestProbe`), and blends last. This removes the rings.

[simondevyoutube/Shaders_RadianceCascades](https://github.com/simondevyoutube/Shaders_RadianceCascades) keeps the steps apart, which reads more easily:
`shaders/cascades.glsl` (`_CalculateRange`, `FindBilinearPositions`, `SampleRadiance_SDF`, `SampleMergedRadiance_Bilinear`), then a compute, a merge and a final pass that sums cascade 0. The brush writes a distance directly (`copy-sdf-fragment-shader.glsl`), so it needs no jump flood.

Reading: [Building Real-Time Global Illumination](https://jason.today/rc) by Jason McGhee, an article with live canvases, and part two of the [GM Shaders guide](https://mini.gmshaders.com/p/radiance-cascades2).
[Holographic Radiance Cascades](https://arxiv.org/abs/2505.02041) (Freeman, Sannikov, Margel, 2025) shows where the classic method fails: a small lamp far behind an edge has a penumbra narrower than the probe spacing. It keeps full resolution across the direction of travel, thins probes only along it, and builds long rays by joining short ones.

## The native version (`LightTableScene.swift`, `LightTablePage.swift`)
Same: jump flood, distance field, 6 cascades with spacing x2 and length x4, direction-first tiles, pre-averaging, the bilinear fix.
Different:
- Metal compute kernels (`seedFlood`, `jumpFlood`, `distanceField`, `gather`), half-float textures, integer seeds instead of packed bytes.
- The drawing is a list of capsules (`Stamp`), so it can be undone and drawn again sharply after a resize.
- Walls return half of the light they received in the last frame, which gives bounces for one extra texture read.
- Escaped rays see a faint sky in light mode, so walls also darken the table around them.
- The picture is drawn at full resolution; only light is gathered on the coarser grid (at most about 260,000 probes).
- When nothing moves, no light is computed. The wandering lamps update it every other frame.

## Limits
- Small lamps far away give soft shadows that can look stepped; only the holographic variant cures that.
- A ray takes at most 40 steps, so light that grazes a very long wall may leak a little.
- Bounces need some frames to settle, and lamps outside the window do not count.
- Measured offscreen on this Mac at 770 by 588 points: about 9 ms of GPU time for a frame that gathers light.

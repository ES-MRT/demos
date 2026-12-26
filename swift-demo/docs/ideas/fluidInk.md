# Fluid Ink (`fluidInk`)

## What is special
A page of ink that really flows. Nothing is a recorded animation: the program solves the motion of water on a grid, 60 times a second, and lets it carry colour. Every stroke gives a different picture.

## How the original does it
[PavelDoGreat/WebGL-Fluid-Simulation](https://github.com/PavelDoGreat/WebGL-Fluid-Simulation) (MIT) keeps everything in one file, `script.js`. Each field is a texture and each step is a fragment shader drawn over it with `blit()`. Fields that are read and written use `createDoubleFBO()`, two textures that swap.

1. `initFramebuffers()` makes a coarse velocity field (`SIM_RESOLUTION` 128) and a fine dye field (`DYE_RESOLUTION` 1024).
2. `applyInputs()` and `splatPointer()` run `splatShader`: a Gaussian spot of force and of colour at the pointer.
3. `step()` runs the physics in this order:
   - `curlShader` measures the rotation, `vorticityShader` pushes along its ridges. This gives back the small whirls that a coarse grid loses (`CURL` 30).
   - `divergenceShader` measures where the flow piles up. At the walls the velocity is mirrored.
   - `clearShader` keeps 80 % of the last pressure (`PRESSURE` 0.8) as a first guess, then `pressureShader` runs 20 Jacobi passes.
   - `gradientSubtractShader` removes the pressure slope, so the flow neither piles up nor thins out.
   - `advectionShader` looks backwards along the flow and fetches velocity, then dye, from there.
4. `render()` adds `applyBloom()` (bright parts, shrunk step by step and added back up), `applySunrays()` (16 samples towards the middle) and `displayShaderSource` with a slope-based shading.

## Where the method comes from
- [GPU Gems, chapter 38](https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu) by Mark Harris explains the same passes and the mathematics: split the equation, advect, add forces, project.
- [Real-Time Fluid Dynamics for Games](https://www.dgp.toronto.edu/public_user/stam/reality/Research/pdf/GDC03.pdf) by Jos Stam (after his "Stable Fluids" paper, 1999). Tracing backwards only ever mixes old values, so the simulation cannot blow up at any speed.

## The native version
`Sources/SwiftDemo/Ideas/FluidInkScene.swift` and `FluidInkPage.swift`.

Same: the order of the passes, a coarse and a fine grid, swapped textures, confinement, a pressure that starts from the last one.

Different:
- Metal compute kernels in place of fragment shaders. A step and its picture take about 0.8 ms of GPU time at 1400 x 1000 on an M4.
- Lengths are in stage heights, not grid cells, so window size and grid size do not change how it feels.
- A stroke is a capsule between two pointer positions, not a round spot, so quick strokes have no gaps. It pulls the water towards the speed of the pointer instead of adding force, so it cannot run away.
- Advection takes a midpoint step, which keeps whirls round.
- The pigment field stores colour times amount, and amount. Light mode uses it as ink: the paper loses the light that the pigment does not have (Beer and Lambert), with a darker rim. Dark mode uses the same field as light. The appearance can change in the middle of a stroke.
- The glow is two `MPSImageGaussianBlur` passes over a small copy. There are no sunrays.
- Four slow brushes draw while nobody does, and 260 steps run before the first frame, so the page never opens empty.

## Limits
- 24 Jacobi passes do not remove all divergence; a very fast stroke briefly squeezes the ink.
- Sampling between cells blurs the ink a little each frame. Fine threads fade within some seconds.
- The first frame costs about 0.2 s.
- A strong change of window shape resamples the picture once.
- With Reduce Motion the water moves only while you draw and for 2.5 s after.

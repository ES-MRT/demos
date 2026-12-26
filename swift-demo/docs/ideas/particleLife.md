# Particle Life (`particleLife`)

## What is special
Six colours of dots and a table with 36 numbers. No dot knows what a worm or a cell is, still they form, crawl, hunt and split. The whole design is the rule table, and changing one cell of it changes the world.

## How the original does it
[hunar4321/particle-life](https://github.com/hunar4321/particle-life) (MIT) by Hunar Ahmad.

1. `particle_life.html`: `randomRules()` fills `settings.rules` with a number from -1 to 1 for each pair of colours, from a seed in the address, so a world can be shared.
2. `applyRules()` compares every atom with every other. Inside the radius of the colour the force is the rule divided by the distance along x and y, a pull of constant strength.
3. The speed is damped by `viscosity`, the force is scaled by `time_scale`, walls bounce or push back, and a click sends a `pulse`.
4. `exploreParameters()` changes one rule now and then, always to the opposite sign, to wander through worlds.
5. `particle_life/src/ofApp.cpp` does the same in C++ with openFrameworks. `interaction()` takes two groups of one colour, so the compiler can use vector instructions, and adds a radius for each pair.

## Where the idea comes from
- [Clusters](https://ventrella.com/Clusters/) by Jeffrey Ventrella: coloured particles with uneven attraction, and presets named after what they look like. The page itself says it inspired Particle Life.
- [tom-mohr/particle-life](https://github.com/tom-mohr/particle-life) by Tom Mohr: `Accelerator` turns a rule and a distance into a push, distances are relative to the reach, and `Physics.makeContainers()` sorts dots so only near ones are compared.
- [Particle Life in WebGPU](https://lisyarus.github.io/blog/posts/particle-life-simulation-in-browser-using-webgpu.html) by Nikita Lisitsa: why uneven forces add energy, friction as a power of time, and a grid on the graphics processor (count, prefix sum, sort).

## The native version
`Sources/SwiftDemo/Ideas/ParticleLifeScene.swift` and `ParticleLifePage.swift`.

Same: the table, one-sided forces, friction, a pulse.

Different:
- The force depends on the distance: always apart when very near, then a tent that peaks halfway to the edge of the reach. Dots keep their distance and build lattices instead of falling into a point.
- The world wraps around, so nothing gathers at walls. Its area is fixed: a small window shows the same life, only smaller.
- One compute kernel compares all 7,168 dots with all others. That takes about 2 ms a frame on an M4 with the drawing, so the grid of the WebGPU article is not needed.
- The presets (Cells, Worms, Chasers, Strands, Crystals) are rules around a ring: every colour treats the next one the same way. That keeps the six colours equal and the result reliable.
- The table is a grid of real buttons. Click, arrow keys, context menu and VoiceOver change a cell.
- Light mode is drawn as watercolour on paper, dark mode as light.

## Limits
- The work grows with the square of the number of dots. From about 15,000 on it needs the grid.
- One reach for all pairs; the C++ original has one for each.
- After some minutes some presets settle. Pulse or the pointer wake them.
- The first frame costs about 0.3 s, for 260 steps of life before you look.
- With Reduce Motion the page opens as a still picture until you press Play.

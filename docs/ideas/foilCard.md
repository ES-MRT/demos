# Foil Card

A trading card that behaves like a printed object: it tilts in real perspective, its foil changes color with
the angle, its layers lie at different depths and it casts a soft shadow. The card, its bird and its text are original.

## How the originals do it

**ShaderKit** (James Rochabrun, MIT), https://github.com/jamesrochabrun/ShaderKit
1. `Containers/HolographicCardContainer.swift` turns a drag into a `tilt` pair and applies a `CATransform3D` with `m34 = -1/1000`.
2. It passes `tilt` and `time` to every effect inside it with `.shaderContext(tilt:time:touchPosition:)`.
3. Each effect is a `[[stitchable]]` function for `layerEffect`. `foil` in `Shaders/FoilEffectsShaders.metal` adds three sine waves to a rainbow whose phase depends on the tilt.
4. `glitter`, same file, divides the card into cells; a random number per cell decides when it flashes.
5. `Shaders/EtchedFoilShader.metal` runs two rainbows against each other and shows them mostly on fine diagonal lines, then blends with a color dodge.
6. `Shaders/StarburstShaders.metal` uses the angle around the center as the hue.

**Holographic Foil Cards** (Daniel Ilett, MIT), https://github.com/daniel-ilett/shaders-holo-card
- A Unity scene. `Assets/Shaders/CardArtworkHolo.shadergraph` draws the foil; `StencilMask.shader` lets objects behind the card show only inside its window, so the depth is real geometry.

**pokemon-cards-css** (Simon Goellner, GPL-3.0; only the idea was studied), https://github.com/simeydotme/pokemon-cards-css
- `Card.svelte` writes the pointer position, sprung, into CSS variables. The style sheets move stacked gradients with them and mix the gradients with `color-dodge` and other blend modes. No shader at all.

**Technique**
- Diffraction gratings explained by Alan Zucconi: https://www.alanzucconi.com/2017/07/15/cd-rom-shader-1/
- Sparkles that depend on the view angle, by Alexander Ameye: https://alexanderameye.github.io/notes/holographic-card-shader/

## The native version

Files: `Ideas/FoilCardPage.swift`, `Ideas/FoilCardScene.swift`.

1. `CardArt` draws six front layers and the back in SwiftUI. `GPU.picture` turns them into textures with smaller copies, so they stay clean at any size.
2. The fragment shader `foilCard` sends one ray per pixel and cuts it with the tilted card. There is no mesh. The border comes from a rounded-rectangle distance, the paper edge from five planes one after the other.
3. Parallax: a layer at depth `z` is read at `hit + slide * z`, where `slide` is the ray's sideways movement in card space. The bird has a negative depth and floats over the border.
4. Foil: `diffract(u)` adds the wavelengths `spacing * u / n` for n = 1 to 5. `u` is the groove direction times (direction to light + direction to eye).
5. The five finishes only choose the groove direction: straight, contour lines, random flakes, rays, shards.
6. The shadow is the same card test, done from the wall toward the lamp.
7. SwiftUI's own `Spring.update` moves the tilt and the flip. Its solution is exact, so the frame rate does not matter.

**Same:** pointer drives tilt and light together, cells for glitter, dodge-like mixing.
**Different:** one physical rule for all finishes instead of one recipe each; exact perspective and real layer depth in a single flat pass.

## Limits

- One lamp, no reflections of the surroundings, no bending of the card.
- Glitter flakes are computed at screen resolution, so very small windows show fewer distinct flakes.
- With Reduce Motion the card does not sway and turns over at once.

# Magnetic Type (`magneticType`)

## What is special
Each letter of a huge headline has its own weight and width, and both follow the pointer. The headline stays exactly as wide as the poster, so letters visibly take room from each other.

## How the original does it
**[React Bits, VariableProximity.jsx](https://github.com/DavidHDev/react-bits/blob/main/src/content/TextAnimations/VariableProximity/VariableProximity.jsx)**
1. The text is split into words and letters, each letter a `span`. `parseSettings` reads two sets of axis values, one for far and one for near.
2. `measure()` asks each letter for its box and takes the distance from its centre to the pointer.
3. `strengthAt()` turns the distance into 0 to 1 with a linear, squared or Gaussian falloff.
4. `tick()` moves each letter's level towards its target with `1 - exp(-delta / time)`, which does not depend on the frame rate.
5. `settingsAt(level)` mixes the axes and writes `font-variation-settings`, only if the string changed. The browser rasterises and lays out again.
6. `waveAt()` sends a wave through the letters while no pointer is near.
7. Line breaks are measured at rest and then fixed, so swelling letters cannot make a word jump to the next line.

**Reading:** [SuperHi's lesson on reactive type](https://library.superhi.com/posts/how-to-make-reactive-type-as-seen-on-the-airbnb-cereal-site) does it in about 15 lines with `exp(-0.003 * distance)` for scale and weight. [Pixelambacht](https://pixelambacht.nl/2017/variable-hover-effects/) explains the price: a wider letter pushes its neighbours. A grade axis avoids that; changing weight and width against each other mostly fails. [Axis-Praxis](https://www.axis-praxis.org/) is the classic place to try axes by hand.

## The native version
The system font is variable. `CTFontCopyVariationAxes` lists weight 1 to 1000, width 30 to 150, optical size 17 to 96 and a hidden grade axis.

1. **Read the corners once.** `LetterMaster` asks Core Text for each letter at 3 weights and 5 widths. The stops sit where the font's axes bend. All fifteen outlines have the same points in the same order.
2. **Mix points.** Between the stops, a frame mixes four outlines. That is how variable fonts work inside, and it avoids making a new `CTFont` per letter and frame (about 0.1 to 0.2 ms each here). A test compares the result with the font.
3. **Bell curve and spring.** Distance gives a strength, which pulls a damped spring in fixed steps of 1/240 s. Letters overshoot, unlike with the exponential in the original.
4. **Fixed width.** Halving finds the one base width at which the row fills the poster. The pushing that Pixelambacht warns about becomes the subject.
5. **Rows trade height** in the same way, by font size, so strokes are never stretched.
6. **Push and Pull** move and slant the letters instead. An unseen pointer wanders when yours is away.

Arrow keys move the pull from letter to letter, and so does VoiceOver's adjust action. With Reduce Motion there is no wave and no spring; letters go straight to their place.

## Limits
- Capital letters and signs with a single glyph in the system font. Emoji are left out, and kerning pairs are ignored.
- In very wide windows with few letters the width axis ends at 150, and the rest becomes space between letters.
- The fifteen outlines are close to the font, not identical: the advance is within 2 percent of the em.

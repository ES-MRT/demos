# Flap Board (`flapBoard`)

## What is special
A split-flap board changes by going through all the letters in between. The rhythm, the noise and the uneven finish come from the machine, not from an animator.

## The machine
Each cell has a drum with hinged flaps. The front of a flap carries the upper half of one character, its back the lower half of the next one. The drum turns one way; a catch holds the top flap until it slips and falls. Scott Bezek's [splitflap](https://github.com/scottbez1/splitflap) builds this with stepper motors and 40 or 52 flaps, some of them plain colours. [Wikipedia](https://en.wikipedia.org/wiki/Split-flap_display) has the history: stations and airports from the 1960s on, and a Boston railway that played the clatter through speakers when the boards went digital.

## How the originals do it
**[magnum6actual/flipoff](https://github.com/magnum6actual/flipoff)**, plain JavaScript:
1. `js/constants.js` has a 22 by 5 grid, a 25 ms stagger and six scramble colours.
2. `Board.displayMessage()` centres the lines (`_formatToGrid`), compares them with the old grid and calls only the tiles that change, each a little later.
3. `Tile.scrambleTo()` shows 10 to 13 *random* characters, 70 ms each, on changing backgrounds. It sets the final one and tips the tile by 8 degrees.
4. One recorded sound plays for the whole change.

It is a convincing impression, but no flap falls and the order is not that of a drum.

**[yannickl/Splitflap](https://github.com/yannickl/Splitflap)**, UIKit:
1. `SplitflapTokens.swift` lists tokens in drum order. `FlapView.displayNextToken()` steps through them until the target.
2. Each `FlapView` has four half tiles, a "tic" and a "tac" pair. One pair shows the old token, the other waits with the new one.
3. `setupAnimations()` sets `m34` for perspective and rotates the upper front tile to 90 degrees (three quarters of the time, ease in), then the lower back tile from 90 degrees to flat.
4. `TileView` cuts the letter by giving a full-height label to a half-height view that clips.

## The native version
- `Flap` is a small value: shown flap, phase, flaps to go. `step` turns it in drum order, and the last flap falls slower. Turning back one letter costs a nearly full turn, as on the real thing.
- Drawing takes two instanced Metal calls. The first draws all cells at rest: the next flap above, the old one below. The second draws only the falling halves.
- A falling half is one quad with its hinge on the middle line. The vertex shader writes depth into `w`, so the GPU gives perspective and correct letters for free.
- The fragment shader adds the slit, axle notches, light on the tipping plate and the closing shadow.
- Letters come from one Core Text picture with mipmaps, so one size serves every window.
- `FlapMessage.lines` writes each message for the grid at hand. Narrow boards give a train two rows.
- `Clatter` makes six taps from decaying noise and a short ring. It is off until you turn it on.
- Press or drag on the board to send single drums once around.

## Limits
- One flap falls at a time; real drums at speed have several in the air.
- At most 230 cells, so a large window gets larger letters instead of more.
- The trains are invented. Their times count from the current time when the message starts.

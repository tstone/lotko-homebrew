# Art direction

Lotko's art comes in two looks. Both are drawn for a 128×32 RGB DMD.

- [environments.md](environments.md): places. Painted backgrounds in the style of early-90s VGA adventure games,
  generated with Midjourney and reduced to the panel by hand. They play for a few seconds at a mode's start and
  completion. The intro background (`src/assets/dmd/bg/forest-light.png`) is the reference.
- [flavor.md](flavor.md): things that move and report progress (vats, roots, the Steward, splatters). These are pixel
  art drawn by Rust image generators. The Helix Vaults vats (`src/helix/vat_generator.rs`) are the reference.

Both looks share one world (the city's white and aluminum, the forest's roots), one light on the panel and one set of
reserved colors.

## Making a place's background

1. Read [environments.md](environments.md) and the place's **Scene** section in [../city/](../city/README.md).
2. Write the prompt from the template in environments.md, using the place's camera, light, objects and state.
3. Generate it, and download the grid's four images.
4. Run the VS Code task **midjourney: import downloads** and pick the place and shot. It moves the images from
   Downloads to `art-src/{place}/{shot}/` and opens a sheet of the four as the panel shows them, with each one's
   numbers printed against the intro's.
5. Run **midjourney: make plate** and pick the image. It writes the plate, `src/assets/dmd/intro/{place}_start.png`,
   which the place's intro scene plays, and opens frames of the scene playing it.
6. Check it on the glass. Each place's intro plays in the scoop as its mode starts, once its plate is made.

A place whose subject moves (Skyrail's train arriving) can have a moving plate instead. Animate the chosen image in
Midjourney with low motion and a still camera, download the clips, import them the same way, and run **midjourney:
animate plate**. It needs ffmpeg (`scoop install ffmpeg`). It takes the clip's first 4 seconds at 20 frames a second,
balances them all alike, puts them on one palette at the panel's levels, and holds back small changes between frames,
so still areas don't sparkle. It writes `{place}_start.gif`, whose scene plays the frames with the plate held still,
and opens a GIF of the scene as the panel shows it. The game finds the plate by name, so the place's entry in
`Mode::intro` names the `.gif`.

The completion shot goes the same way, as the shot `completion`: import the overrun images with
`scripts/midjourney-import.sh {place} completion`, then `scripts/plate.sh make {place} completion {n}`. It writes
`{place}_completion.png`, and frames of the place's completion scene (`src/assets/dmd/completion/{place}.scene`)
playing, for a place that has one. Tier 1's places have none: they complete with the ball in play, where a scene goes
unseen.

The place's page in the mode select menu (`src/assets/dmd/mode_select/{place}.scene`) shows the plate behind its name,
held where the intro starts. Choosing it hands the page to the intro unchanged: the intro starts on the same frame and
fades the name out as the camera moves. Making a plate keeps the page in step; after changing an intro scene by hand,
`scripts/plate.sh menu {place}` does it and writes the handoff to `art-src/{place}/start/menu.png`.

Generate the clean version first. Use it as the image and style reference for the overrun version, so the two share
a camera.

The scripts behind the tasks are `scripts/midjourney-import.sh` and `scripts/plate.sh`, which runs
`examples/plate.rs`.

## The panel, in numbers

The PIN2DMD driver (`frontbox-dmd/src/pin2dmd.rs`) sends 6 bits a channel (64 levels) through a gamma of 2.2, by
default with no dithering. A channel's 8-bit value comes out as:

| Value in the image | Level on the panel |
|---|---|
| 0–27 | off |
| 28–46 | 1 |
| 47–58 | 2 |
| 59–68 | 3 |
| 69–76 | 4 |
| 77–83 | 5 |

The bottom 11% of the range is black, and the next 20% holds only a handful of levels. Shadows that should hold
detail need their brightest channel at 45 or above. A smooth gradient below about 70 bands into steps.

How the reference images measure up:

| Image | Panel colors | Brightest channel (10th / 50th / 90th percentile) | Pixels shown black | Mean saturation |
|---|---|---|---|---|
| `bg/forest-light.png` | 2148 | 41 / 111 / 206 | 2% | 0.77 |
| `neon-blue.png` | 596 | 0 / 83 / 254 | 39% | 0.71 |
| `lotko.png` | 274 | 16 / 19 / 255 | 60% | 0.38 |

The forest image looks rich on the glass because almost none of it falls below black, most of it sits in the middle
values, and it's strongly saturated within one hue family (teal and cyan), with a little warm yellow-green. Images
with large black areas and a few bright marks look thin next to it.

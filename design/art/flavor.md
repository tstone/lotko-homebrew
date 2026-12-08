# Flavor

The things on the DMD that move or report: a mode's working parts (vats, the fan, the gauge), roots growing, the
Steward speaking, splatters, quest cards. They're pixel art drawn by Rust image and shape generators, so a scene can
drive them with settings (a level, a hue, how hard the Steward is speaking). See [README.md](README.md) for the
panel's numbers.

The Helix Vaults vats (`src/helix/vat_generator.rs`) are the reference: a glass tube between metal caps, full of
glowing liquid that bubbles and sinks as the vat drains.

## The look

Where environments are painted, flavor is drawn: an object, clearly made, in a few flat tones.

- **Flat tones with hard edges.** Each material has 3–4 tones, from shadow to highlight, with hard edges between
  them. A DMD shows that better than a gradient, which bands in the dark range.
- **Smooth silhouettes.** Edges are sampled several times a pixel (the vat samples 4×4) and blended into what's
  behind, so an outline is smooth without a soft inside.
- **No outlines.** Parts are separated by value, by a lit edge, and by a one-pixel dark seam where two parts meet.
- **Light from the upper left.** The lit side of glass, metal and plastic is on the left, and a highlight runs down
  left of the middle. Every generator uses this direction, so objects shown together agree.
- **A clear background.** A generator draws only its object, so a scene can place it over black, a color or an
  environment plate. Glass is see-through and darkens what's behind it.
- **Light sources glow.** The liquid, a visor, a glowing root: these are the brightest, most saturated thing in the
  image, and the materials around them stay greyed and mid-value so they stand out.

## Materials

Generators share these tones (from `vat_generator.rs` and `steward_generator.rs`). A new generator uses them before
making new ones, so the vats, the Steward and what comes next look like they're from one city.

| Material | Tones, shadow to highlight | Use |
|---|---|---|
| White plastic | `#6B788F` `#BDC7D9` `#FAFCFF` | The city's shells: the Steward, Sentinels, cameras, housings |
| Silver metal | `#333847` `#616B80` `#99A3B5` `#EDF2FF` | Caps, frames, rails |
| Gunmetal | `#1A1C26` `#363B4A` `#5C6378` | The city when it turns hostile |
| Glass | `#4D5973` (shaded edge), `#9EB3CC` (lit edge) | Tubes, domes, visors |
| Seam | `#21242B` | The line where two parts meet |

Gunmetal's shadow tone (`#1A1C26`) is below the panel's black, so it shows as off: gunmetal shapes need their middle
tone to carry the silhouette.

Still to define: the forest's materials (bark, moss, the glow in the roots). They should match the environments'
forest (deep brown-greys, moss, yellow-green and amber glow).

## Color

- **Hue as a setting.** A generator that shows a mode's thing takes its color as a setting (the vat's `hue`), so one
  generator serves every mode in that mode's color from DESIGN.md's tier table.
- **Reserved colors** are the same as everywhere: pure red is the Steward's, the forest's green is the forest's,
  turquoise is saves, pink is combos.

## Motion

- **Two kinds of motion.** A steady background motion that shows the thing is alive (bubbles rising, the surface
  rippling) and one meaningful change that shows progress (the level sinking). Keep them apart: the background motion
  is small and constant, and the meaningful change is big and only happens when something happened.
- **Loops are exact.** Everything that moves repeats every `period`, so a scene whose duration is a multiple of it
  loops without a jump.
- **Slow and small.** Under a pixel a frame moves smoothly. Fast motion and single-pixel flicker shimmer on the panel.
- **Variants.** Several of one thing side by side each take their own `variant`, so they don't move in step.
- **Depth by size, not scale.** A copy set further back is generated smaller and dimmed, not scaled down, so its edges
  stay as sharp as a nearer one's.

## Roots

The root (`src/roots/root_generator.rs`) has a good shape: wide at the base, tapering, knotted edges, rootlets
branching off once the tip passes. It's one flat area, though, filled by the scene, so it has none of the vats' depth.

To bring it up to the vats:

- **Form:** bark in 3 tones: a dark underside, the body, and a lit edge along the top-left of each root.
- **Glow:** a seam of the forest's yellow-green glow along the root, brightest near the tip where it's growing. This is
  what's left lit when the city goes dark (Caldera Generator), so it should be able to stand on its own.
- **Growth:** the tip is lighter and greener than the old wood behind it.
- **Over an environment:** the roots in the takeover grow over a start plate, so their dark tones need to stay above
  the panel's black and their lit edge needs to read against white architecture.

## The Steward

The Steward is a sleek modern appliance: the city's design language made into an object. The generator
(`src/steward/steward_generator.rs`) draws it as a 32x32, straight on: a slim pillar with rounded ends, a silver ring
around a vent in its top, and one red slit down its middle. Its shell is split into panels (a seam around its waist and
down each side), with a column of three small red status lights on the right panel and a vent grille on the lower
left, and tubes and wires run out of its sides and off the image: on each side a ribbed silver conduit and a
rubber hose, bending in smooth arcs, and a red and a dark wire routed neatly as a pair, in straight runs across and down. A plain pillar read as a soda can; the wiring makes it machinery plugged
into the city. It slides out from the left of the DMD for each of its
lines, its slit following the voice, and back once it's said it (`src/steward/speaking.rs`, played by the callout
queue after the chime). The higher the player has got up the city, the more of a foe it looks. The Sentinels show it
in the flavor panel (`dmd/flavor/steward.scene`), and `dmd/steward_test.scene` is the slide on its own, to try out.

- **No face, no body.** A white form, paneled and wired in: a rounded pillar, a disc, or a lens set in a polished white
  ring. Large-radius corners, one chamfered edge catching the light as a one-pixel bright line.
- **One main light.** Its main feature is a red light (255, 0, 0): a ring, a pill or a point. It breathes slowly when
  idle. Small red status lights on its panels are the only other lights.
- **Speech** pulses the light with each syllable and spills red over the white around it (the existing `speech`
  setting carries over).
- **Menace** moves it from the servant it presents itself as to a foe: the white goes to gunmetal, the light
  tightens from a soft glow to a hard narrow slit, and the light on it moves from above to below (the existing
  `menace` setting carries over).
- **Breaking down,** as the Steward's integrity falls: segments of the shell slipping out of line, the light
  stuttering, lines of the image shifting.

The Sentinels and the cameras share its design: white, rounded, seamless, each with one red light. A camera is a small
white dome with a red point.

## Open questions

- The forest's material tones.
- The Steward's final shape: pillar, disc or ring.
- Whether splatters and quest cards are generators, or drawn by hand in these rules.

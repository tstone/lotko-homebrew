# Environments

Places: the backgrounds the DMD shows at a mode's start and completion. See [README.md](README.md) for how they're
made and for the panel's numbers.

## The look

Early-90s VGA adventure game backgrounds: painted scenes with soft gradients, atmospheric depth and strong colored
light, where the camera drifts slowly across a still picture. Sierra's VGA games are the touchstone (King's Quest V
and VI, Quest for Glory, Space Quest IV). It isn't strict period accuracy; it's that flavor.

What sets it apart from the pixel art common online:

| This look | Not this |
|---|---|
| Painted, then reduced to pixels | Drawn pixel by pixel |
| Shapes separated by value and color | Black outlines around every shape |
| Soft gradients, with some dithering in skies and shadow | Flat cel shading |
| Atmospheric depth: far things paler and closer to the sky's color | Every plane at the same contrast |
| Light with a color and a source: shafts, glows, pools | Even, sourceless light |
| A scene to look into | A sprite on a backdrop |

The intro background, `src/assets/dmd/bg/forest-light.png`, is the reference: a 128×67 plate panned vertically.

## The world

### The city: Cascadia Prime

Ultra-modern and clean, between solarpunk and cyberpunk: as clean and green-roofed as solarpunk, as watched and
controlled as cyberpunk. The design language is a premium consumer product at the scale of a city: white and
aluminum.

- **Materials:** white composite panels, brushed and anodized aluminum, frosted and clear glass, pale concrete.
- **Form:** clean lines, large-radius corners, chamfered edges, seamless surfaces, no visible fasteners. Thin seams
  between panels.
- **Light:** cold white, cyan and pale blue, from strips and panels set into the architecture. Light from no visible
  fixture.
- **Nature, as the city keeps it:** manicured and geometric. Lawns in rectangles, hedges trimmed into blocks, single
  trees in white planters. Bright, even, young green.
- **The Steward:** cameras and sensors everywhere, each a small white housing with a red light. Red in a city scene is
  always the Steward's eye.
- **People:** none. The city is shown empty and automated, which also suits the panel (figures shrink to a few
  pixels).

### The forest: the Kilmore Oaks

Old, cold and hostile, not a garden. The forest was here first; the city was built on top of it, and now the forest
is taking the city back.

- **Roots** are the forest's main shape. They're thick, gnarled and dark, wrapping around everything, and they break
  through floors, walls and glass.
- **Bark and moss:** deep brown-greys, moss green, lichen.
- **Its light:** bioluminescent yellow-green and amber, seeping from the roots and the cracks they make. When the city
  goes dark, the roots are what still glows.
- **Spores:** small violet motes in the air.
- Its green is old and dark, the opposite of the city's bright lawn green.

### Overrun

A place the forest has taken looks like urban decay, but the decay is in this clean futuristic city and the roots
are what cause it.

- Roots wrapped around columns, railings, pipes and machines, holding them.
- White panels cracked, buckled, hanging loose or fallen. Glass shattered with roots threaded through it.
- Moss and stains running down from the seams over the white. White turned grey-green.
- Standing water, reflecting what light there is.
- Dead screens, dark light strips, a red camera light flickering or out.
- Light shafts through broken roofs, leaves and spores drifting through them.
- The city's tidy greenery overgrown or strangled by the old roots.

## Two shots per place

Each place has two backgrounds from **the same camera**:

- **Start:** the place as the Steward keeps it, the moment the forest arrives. It's clean and lit, with at most one
  sign of what's coming (a hairline crack, a root tip at the edge of frame, a stain). It plays in the scoop for 3–4
  seconds as the mode starts, under the Steward's alert.
- **Completion:** the same view, overrun. It plays as the mode completes, after the takeover (DESIGN.md's takeover
  template: the start backdrop, then roots cover it).

Keeping the camera the same is what lets the takeover read: generated roots grow over the start plate, then it fades
to the completion plate underneath them.

## Light across the climb

The climb happens over one night. Each tier is later than the one below it, and the finale is at dawn.

| Step | Places | Time | Light |
|---|---|---|---|
| Tier 1 | Meridian Basins, Cargo Quay | Dusk, rain | The last of the day, low and grey-blue, with fog off the river. Work lights come on |
| Gate 1 | Nimbus Promenade | Blue hour | The sky deep blue, the plaza's lanterns lit |
| Tier 2 | Hydro Core, Helix Vaults, Skyrail Station | Night | Artificial light only: the places' own glow, the city lights below |
| Tier 3 | Apex Terraces, Halcyon Vents | The small hours | Thin, cold air. Moonlight, and the last lit windows |
| Gate 2 | Caldera Generator | The darkest hour | The power fails. Only the roots and the caldera's ember glow |
| Finale | Solarium Atrium, Spire Core | Dawn | First light on the glass, catching it before anything below |

The game start line, *"Good morning, residents"*, then lands on a city that won't see one.

## Color

- **One family, one accent.** Each scene has a dominant hue family that fills most of the frame (its time of day and
  place) and one accent: the mode's color, from DESIGN.md's tier table. The intro is teal and cyan with a little
  yellow-green.
- **Saturated middle values.** Most of the frame sits between 60 and 200 in its brightest channel. No large black
  areas: the deepest shadow is a dark version of the scene's hue, at 45 or above in its brightest channel, not black.
- **Light sources are the brightest pixels.** A lamp, a vat or a glowing root can go to full brightness: on an LED
  panel, a lit point glows. Nothing that isn't a light source goes above about 220.
- **Reserved colors.** Pure red (255, 0, 0) is only the Steward: its cameras and lights. The forest's green is the
  forest's: a city scene's planted green is brighter and yellower, and in the completion shot the old dark green
  takes over.
- **Clean versus overrun.** The start shot is cool and bright (white, aluminum and the place's light). The completion
  shot goes darker and warmer, with the forest's yellow-green and amber glow. The mode's accent stays in both, so
  the place is still recognizable.

## Composition

A 128×32 window is 4:1 and tiny. What reads:

- **One subject.** One recognizable thing (the vats, the crane, the domes) at least 12 pixels tall in the final
  frame, set against what's behind it by value.
- **Three planes at most.** A dark foreground edge, the subject in the middle ground, and a pale background (sky, fog
  or a glow). Atmospheric depth separates them.
- **Big shapes, few edges.** Silhouettes carry the scene. Cables, railings and thin struts thinner than a pixel after
  reduction break up or vanish; leave them out, or make them thick.
- **No text or signage.** Lettering turns to noise at this size. The departures board and similar signs are drawn in
  code, over the plate.
- **A calm band for words.** The last frame of the camera move leaves about 12 rows at the top or bottom fairly
  even (sky, a dark wall, water) so a place name can sit on it.

### Plates and camera moves

A plate is bigger than the panel, and the scene moves the window across it, as the intro does.

| Plate | Generate at | Move | Suits |
|---|---|---|---|
| 128×64 | `--ar 2:1` | Tilt up or down | Height: towers, domes, looking up a shaft, sky down to the street |
| 256×32 to 256×48 | `--ar 16:9`, cropped to a band | Pan across | Width: a quay, a rail line, a row of vats |
| 128×32 | `--ar 4:1` or a crop | Still, or a slow push | A single close subject |

For a 3–4 second intro, move 30–40 pixels at most, eased at the end (the intro uses an ease-out), and hold the last
second still. Faster than about 15 pixels a second shimmers.

## Midjourney

### Ask for a painting, not pixel art

Prompting for "pixel art" gets the online style this direction is avoiding: outlines, chunky sprites and flat color.
Ask for a painted adventure game background and do the pixelation yourself, in the reduction below. Midjourney's
detail averages down into the rich texture the intro has.

### The template

```
1990s hand-painted point-and-click adventure game background, Sierra VGA style, painterly gouache illustration with
visible brushwork and soft dithered gradients, no outlines. [camera and framing] of [the place and its subject],
[a few things in the scene], [the state: pristine or overrun]. [time of day, weather, and light sources].
[the dominant colors and the accent], atmospheric perspective
--ar 2:1 --sref [the style reference] --no photo, photorealistic, 3d render, text, letters, numbers, signage, logos,
people, characters, black outlines, cel shading, pixel art, UI
```

- Lead with the style: Midjourney weights the start of a prompt most, and a long realistic description ahead of
  the style gets a photograph.
- Keep the scene short: a subject and a few things. Every physical detail pulls toward a render.
- Name the light sources and their colors outright ("lit only by the glowing green vats", "cold cyan strip lights").
  Light is most of what the panel shows.
- Use plain words for the city ("white", "clean lines") and for the forest ("massive gnarled oak roots wrapping around", "moss-stained"). Avoid "cyberpunk", which brings
  neon signs, clutter and rain-slicked crowds, and "solarpunk", which brings friendly gardens.
- Don't use `--style raw`. It follows the words literally, and literal words describe a photo. Lower `--stylize`
  if results drift toward glossy concept art.
- Material words from product photography ("brushed aluminum", "chamfered", "wet reflections") pull hardest toward
  a render. Use one at most.
- Use Draft mode while dialing in a look.
- Check the current Midjourney version's parameter names before relying on them; these are V7's.

### Keeping the places together

- **Style reference.** Once one plate is approved, pass it as `--sref` for every place after it, so they share
  brushwork and palette. The intro background, scaled up nearest-neighbor, is worth trying as the first reference.
- **The overrun shot from the clean one.** Use the approved start image as an image prompt, or in Midjourney's
  editor repaint the regions that change, and describe the overrun state. The camera must stay put.
- **Grid first.** Judge the four results at thumbnail size, which is closer to the panel than the full image. A
  result that reads as a thumbnail will read on the DMD.

### Reducing an image to the panel

Midjourney's image is about 100 times the panel's pixels. Most of the look happens here.

1. **Crop** to the plate's shape, placing the subject and the calm band.
2. **Downscale** to the plate size with an averaging filter (box or area), not nearest-neighbor, which keeps
   arbitrary pixels and loses the texture.
3. **Lift the shadows** until the darkest areas you want seen have a brightest channel of 45 or more. Check the
   panel table in README.md.
4. **Push saturation** a little: reduction averages colors toward grey.
5. **Reduce the colors** to 32–64, with light dithering or none. The panel's 64 levels a channel already band the
   darks.
6. **Clean up by hand:** sharpen the subject's silhouette, set light sources to single bright pixels, and remove
   lone pixels that flicker as the window moves.
7. **Check it on the glass**, moving as the scene moves it. What looks right on a monitor is often too dark on the
   panel.

A tool that runs steps 2–5 the same way every time would keep the places consistent with each other. It isn't
built yet.

## Open questions

- Whether a tool should do the reduction, and whether it should reduce each plate to its own colors or a shared
  palette per tier.
- The attract skyline (the city slowly covered by roots) is a place too, and needs a scene.
- Whether the panel's dithering setting should be on for these scenes.

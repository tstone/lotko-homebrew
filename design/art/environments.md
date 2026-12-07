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
- **Mostly dark, a little bright.** About half the frame is dark, two fifths middle, and a tenth bright, and the
  bright tenth is the subject and its light. The intro measures 50 / 40 / 10 (by luminance: dark under 70, bright
  over 170). A frame that's mostly middle values runs together on the panel, however good it looks on a monitor:
  the first Cargo Quay plate measured 25 / 52 / 23 and its shapes couldn't be told apart.
- **Dark, not black.** The deepest shadow is a dark version of the scene's hue, at 45 or above in its brightest
  channel, so the dark half still shows texture rather than going off.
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

- **Close, not wide.** The camera is near the subject, which fills at least half the plate's height: the intro is
  among the trunks, not looking at a forest. An establishing shot of a whole place shrinks everything to a blur.
  Show part of the subject large (the crane's legs and floodlights) rather than all of it small.
- **One subject.** One recognizable thing (the vats, the crane, the domes), set against what's behind it by value:
  dark against light, or lit against dark.
- **Dark frame, lit center.** Dark foreground shapes at the edges (trunks, a wall, the side of a stack) frame a lit
  subject in the middle ground, with a lighter background behind it. Three planes at most.
- **Fog behind, never over.** Haze between the camera and the subject flattens it into the middle values. Keep fog,
  rain and mist behind the subject, where they separate it from the background.
- **Texture at the pixel scale.** Leaves, bark, panel seams and lit windows give neighboring pixels different values,
  which is what makes a plate look sharp rather than soft. The intro's neighboring pixels differ by 16 on average,
  and the first Cargo Quay plate's by 10. Smooth areas (fog, sky, still water) are for the calm band only.
- **Big shapes, few edges.** Silhouettes carry the scene. Cables, railings and thin struts thinner than a pixel after
  reduction break up or vanish; leave them out, or make them thick.
- **No text or signage.** Lettering turns to noise at this size. The departures board and similar signs are drawn in
  code, over the plate.
- **A calm band for words.** The last frame of the camera move leaves about 12 rows at the top or bottom fairly
  even (sky, a dark wall, water) so a place name can sit on it.

### The standard camera

Every place uses the same camera, so the places look like one game and what's learned on one applies to all. A
place's Scene section says only where the camera stands and what fills the frame.

- **Close and low.** The camera stands next to the subject, usually looking up at it. The subject fills half to two
  thirds of the plate's height, and is often cut off by the frame: part of it large rather than all of it small.
- **A 128×43 plate**, from an image generated at `--ar 3:1`, scaled to the panel's width with nothing cropped. Being
  tried: a 2:1 image (128×64) gives the camera more to travel, but the first Cargo Quay plates at 2:1 were harder to
  make out than at 3:1, as less of the image shows at once.
- **A vertical tilt.** The window moves down (or up) the plate's spare rows (11 at 3:1) over 3 seconds, eased at the
  end, and holds still for the last second, as the intro does. Faster than about 15 pixels a second shimmers.
  `examples/plate.rs` sets the tilt to the plate's height when it makes the plate.
- **A dark edge** in the foreground on one side or both, the lit subject in the middle, and the background lighter
  behind it.

The completion shot uses the start shot's camera exactly.

A place that can't be shown this way says why in its Scene section. A wider plate panned sideways (256×48, from
`--ar 16:9` cropped to a band) is the fallback, but it shrinks the subject, so try the standard first.

## Midjourney

### The style reference does the pixels

Prompting for "pixel art" gets the online style this direction is avoiding: outlines, chunky sprites and flat color.
The style reference gets the look instead: [style-reference.png](style-reference.png), the intro background scaled up
8× with hard pixel edges. With it, Midjourney paints in the intro's teal palette with chunky, hard-edged pixels and no
outlines, at about the panel's own pixel size, so little blurs when it's reduced.

Every generation uses it. The second Cargo Quay batch was made without it: it came back as a smooth blue digital
painting, and its soft edges blurred on the panel.

Words for softness work against it. "Painterly", "gouache", "brushwork" and "soft gradients" ask for edges that
blend, and a blended edge is a blurred pixel once reduced.

### The template

```
1990s point-and-click adventure game background, Sierra VGA style, crisp hard-edged shapes, flat areas of color, no
outlines. Low angle close view [where the camera stands, looking at the subject], [the dark shape framing an edge],
[a few things behind]. [the state: pristine or overrun]. [time of day and light sources], [weather] behind the
[subject]. Deep [dominant color] shadows, the [subject] the only bright area, high contrast, strong silhouettes
--ar 3:1 --no photo, photorealistic, 3d render, text, letters, numbers, signage, logos, people, characters, black
outlines, cel shading, pixel art, UI, fog in foreground
```

Attach [style-reference.png](style-reference.png) as a style reference (on the website, drop it on the prompt bar
and choose Style Reference).

- The parts outside the brackets are the same for every place: the style, the reference, the close low camera, the
  contrast and the `--no` list. They carry what makes a plate read on the panel, so change them here rather than in
  one place's prompt.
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

- **One style reference for every place**, so they share palette and pixel structure. Its strength is `--sw`: lower
  it if every place comes back teal, raise it if the pixels go soft.
- **The overrun shot from the clean one.** Use the approved start image as an image prompt, or in Midjourney's
  editor repaint the regions that change, and describe the overrun state. The camera must stay put.
- **Judge at panel size.** A grid thumbnail is still about three times the panel. Zoom out until an image is a
  couple of inches across and look for the dark frame, the lit subject and shapes you can name. The first Cargo Quay
  image looked good as a thumbnail and ran together on the DMD.

### Reducing an image to the panel

Midjourney's image is about 100 times the panel's pixels. `examples/plate.rs` reduces every image the same way,
so the places stay consistent with each other:

1. **Scale** to the panel's width, with nothing cropped: 128×43 from a 3:1 image.
2. **Balance** the luminance to the intro's: half dark and a tenth bright, keeping each pixel's hue.
3. **Lift the darkest values** to where the panel shows them, so the dark half keeps its texture rather than going
   off. They're lifted toward the image's shadow color, the average of its dark pixels, as the hue of a near-black
   pixel is noise: lifted as it is, the faint green in a black container wall became pure green.
4. **Push saturation** back up, as scaling averages colors toward grey.

What the tool can't fix is an image without distinct shapes: balancing only spreads what's there. Its `compare`
command prints two numbers for that:

- **Stretch:** how far the luminance had to be pulled. Much over 1.5 means the image was flat, as fog over the
  subject makes it.
- **Neighbors:** how much neighboring pixels differ, which is texture. The intro has 16.5.

If a plate needs it, clean it up by hand after: sharpen the subject's silhouette, and remove lone pixels that flicker
as the window moves. Making the plate again overwrites the edits.

## Open questions

- Whether plates should be reduced to a shared palette per tier.
- The attract skyline (the city slowly covered by roots) is a place too, and needs a scene.
- Whether the panel's dithering setting should be on for these scenes.

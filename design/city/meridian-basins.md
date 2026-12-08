# Meridian Basins

**Status:** built as spreading growth, except the DMD animations and a wither sound. Scenes are first drafts to tune by
hand, and the wither time is a first guess to tune by playing.

## The place

The hydroponic farms where Cascadia Prime grows its food. Sterile crops grow in shallow water basins, without soil or seasons, tended entirely by the Steward. Nothing grows here that the city didn't plan.

It sits low by the river, it's wet, and it's made for growing. It's the easiest place in the city for the forest to take root, which is why it's one of the first places the player reaches.

## Signature

Growth spreading. The forest's seeds take root in the city's basins, and spread from one basin to the next.

## Gameplay

1. At the start, 2 of the 6 main shots are seeded at random. They flash yellow, the farm's grow lights.
2. Hit a flashing shot and it blooms: green energy bursts from it, and its hex goes dark, as it's done.
3. A bloom spreads to the shots on either side, which start flashing. The outer orbits only have one neighbor, so the
   middle shots spread further. A neighbor that already bloomed has a 35% chance to be spread to: it flashes again,
   and hitting it scores a mode shot. It stays bloomed, so it doesn't add progress.
4. Bloom all 6 shots to complete the mode. That's always 6 hits, and there's always a flashing shot until then.
5. Going 15 seconds without a bloom has an even chance to wither the last one: it goes back to flashing, and the
   shots it spread to go dark unless another bloom or a seed still lights them. If it's spared, it gets another chance
   15 seconds later. This keeps on until there's a bloom, down to the two seeds.

Every bloom fills the arc ramp's lights by a sixth, from the left, and a wither takes a sixth back.

A flashing shot is always something to hit, and a dark one is either done or not reached yet.

Each hit of a Root Lash blooms a flashing shot at random. A shot made during a spore burst blooms it and another
flashing shot.

## Lighting

- **Basins:** a hex flashes yellow when it can be hit, and goes dark once it has bloomed. Both are shot statuses, not
  scenes.
- **Progress:** the arc ramp's lights fill from the left, a sixth per bloom.
- **Bloom** (`bloom.scene`): green energy exploding out from the shot.
- **Completion:** a scene of 7 to 10 bursts firing all over the playfield, in a wondrous display of green.

No intensity scenes as the mode goes on. The blooms and the arc ramp carry it.

## Sound

The farms have no obvious background sound, so there's no bed under the mode. The sound sits on the start and completion sequences, with a light touch on the hits.

**Effects:**

- Start: an air pressure release as the farm's systems react (`sfx/pressure-release-light`).
- Bloom: a short swell of growth, with the bloom scene.
- Wither: none yet (TODO.md, Sound effects needed).
- Completion: the blooms building into one swell, with the completion scene and the DMD animation.

**Callouts:** only at the start and the end.

| Moment | Voice | Line | Recorded |
|---|---|---|---|
| Start | Steward | "Crop contamination detected." | `meridian/crop-contamination-detected` |
| Completion | Steward | "Meridian Basins uninhabitable." | `meridian/meridian-basins-uninhabitable` |
| Completion | Forest | "Ours." | `oak/ours` |

## Display

The DMD shows the scores while the mode runs. It only plays an animation at the start and the completion, a few seconds each.

- **Start:** rows of plants fade in, the farm's neat crops in their basins. Plays with the pressure release and the Steward's line.
- **Completion** (`dmd/completion/meridian_basins.scene`, with the playfield's bursts): the grow lights fail and the
  Steward's camera stutters out, then the start plate fades into the completion plate, the same rows taken, as the
  forest's light comes up. Quiet, with no impact. Until `meridian_basins_completion.png` is made, only its playfield
  lights play.

## Scene

The start and completion backgrounds, by [../art/environments.md](../art/environments.md).

- **Time and light:** dusk, light rain. The grey-blue end of the day through a glass roof, and rows of pale
  yellow-white grow lights over the basins.
- **Colors:** grey-blue and teal, with the grow lights' olive-yellow as the accent.
- **Camera:** low over the nearest basin, by the standard camera. The crops in the nearest basins fill the frame,
  large and lit, with the rows behind them going into the dark and the grow lamps above. No tilt: the plate holds
  still on the crop row, and the Steward's red camera light at the end of the row pulses twice, slowly, as it
  watches over the plan. The pulse is a layer of the scene over the plate, at the light's place in it.
- **Subject:** the crops in the nearest basins, seen large.
- **In the scene:** long shallow white basins of still water, crops all the same height, lines of grow lamps overhead,
  an aluminum gantry with a tending arm, a white camera with a red light at the end of a row, the river's fog beyond
  the glass.
- **Start:** spotless and symmetrical. One dark crack across the floor of the nearest basin, and a thread of root in
  the water.
- **Completion:** the same rows with roots breaking up out of the basins and wrapping the gantry. The basins are
  cracked and spilling, the crops strangled and brown, and moss creeps over the white. Grow lamps are dead or
  hanging, the forest's glow is in the water, and rain comes in through broken panes.
- **Mood:** sterile and calm, then quietly taken: nothing left of the plan.

## To build

- A wither sound, and maybe a scene of the bloom draining away.
- DMD animations for the start (rows of plants fading in) and the completion (roots wrapping the plants), each with its sound.

## Open questions

- Whether 15 seconds to wither is too harsh or too soft.

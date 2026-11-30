# Next whitewood

What the next whitewood needs. The current one has temporary art, and some inserts haven't worked out. Delete an
item once it's on the new whitewood's drawings.

## City map

- **An insert for every place.** The map has six inserts (`hardware/city_map.rs`) for the original districts, and
  Cargo Quay has none. It needs room for every place in [design/city/](design/city/README.md), eleven today.
- **Lay it out by tier.** The map is three tiers with a gate between each, ending at the finale (Solarium Atrium, then
  Spire Core). The inserts could follow that climb up the playfield.
- Maybe a way to show which places connect.
- Keep the spore count bar (16 LEDs) near the map, or decide where Charge goes.

## Hexes → arrows

The hex inserts on the six main shots haven't worked as well as hoped. Replace each with a large arrow, and a strip of
1 to 4 LEDs.

- The hexes carry a lot today, and each needs a new home (DESIGN.md, the hex table and the mode lighting):
  - Center: district mode and qualifier (lit shots are white).
  - Outer ring: spread roots (6 segments on the orbits), lock lit (lift ramp), Apex's segments, combo routes pulsing
    pink, Hydro's spinning next shot.
  - Whole hex: Cargo Quay stacks, Skyrail's comet running across the hexes to a station.
- Spread roots moving to their own inserts (below) takes the largest user off the rings.
- Decide how many LEDs per strip, and whether it's the same on every shot. Anything counted in sixes on a ring today
  needs a new count.

## Roots

- **Three long inserts for spread roots**, one per orbit (left, center, right), each filling as that orbit's roots
  grow. Replaces the orbit hexes' outer rings.
- **Root Lash progress?** The lash is armed on the action button, then roots stop growing for 50 playfield switch
  hits. Something could show the cooldown running down, or a lash being armed.

## Saves

- **Outlane saves.** An 8x PCB strip along each long outlane path. One save per side, earned by filling that side's two
  sling post rings, and kept between balls (DESIGN.md, Outlane saves).
- To decide: whether the strip shows the save lit, the progress toward it, or both. The sling rings show progress
  today.

## Groundswell

- **Something to show Groundswell.** It isn't on the map, and spreading roots lights it. Today the drop target strips
  fill deep moss toward it, but only while a target is standing. An insert for Groundswell being lit, or ready.

## Steward

- **Sentinels countdown.** Something showing how long until the Steward sends the Sentinels: the main shots left on
  the Surveillance deadline (12 today).

## Open questions

- Do the long roots inserts and a Groundswell insert work together, e.g. roots leading to it?
- Heartwood has no insert either.

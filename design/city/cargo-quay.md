# Cargo Quay

**Status:** built as pushing containers to the crane, except the sounds, its own callouts and the DMD. Scenes are first
drafts to tune by hand. A tier 1 district, with Meridian Basins.

## The place

The city's river freight terminal, where everything Cascadia Prime doesn't make for itself comes in. Autonomous barges move along the river, cargo drones fly overhead, gantry cranes lift containers onto the quay, and lift locks raise vessels between the river and the city. The Steward routes every container.

## Signature

The gantry crane. The forest pushes the city's own containers onto it.

## Gameplay

The lift ramp is the crane. It stays down until both containers are in, as its coil buzzes while holding it up.
The other five main shots are the quay, in a row toward the crane: left orbit, dome ramp, arc ramp, center orbit, and the right orbit on the far side.

1. Two containers start on main shots, in one of three layouts. Each takes 5 pushes to get both to the crane:
   - left orbit and center orbit
   - left orbit and right orbit
   - dome ramp and arc ramp
2. Hit a container's shot to push it one shot toward the crane. Once a mode, a hit has a 1 in 3 chance to push it two
   shots instead. It's only rolled 2 or more shots from the crane, so it isn't spent on the last step.
3. A container pushed onto the other one's shot stacks on it, and from then on one hit pushes both.
4. Until both are in, a crane shot (the lift ramp) pulls the container farthest out one shot closer, or both if
   they're stacked. The orbits are the hardest shots and two layouts start a container on one, so a player is never
   stuck on them.
5. Once both are in, the ramp goes up and the crane flashes. Shoot the lift ramp to lift them and complete the mode.
6. Each hit of a Root Lash pushes a container at random, or makes the crane shot once both are in. A shot during a
   spore burst pushes twice.

Single ball, no timer, and nothing pushes back. It's a tier 1 mode, so it's kept straightforward.

## Lighting

All in `assets/leds/cargo_quay/`.

- **Containers:** a container lights its hex center orange, and a stack lights the whole hex. Shot statuses, not
  scenes.
- **Push** (`push.scene`): the container slides from one hex to the next with a short tail. The city map shows the
  pushes so far.
- **Crane ready:** the lift ramp goes up, and its hex center and the bolt under it flash orange.
- **Completion** (in `dmd/completion/cargo_quay.scene`, with the display): a white flash and an orange shockwave from the crane, then green spreads over the
  playfield from it.

## Sound

The quay has an obvious background sound: cranes, horns, and water against the hulls. Stand-ins are in place:
`latch-heavy1` for a push, `motor1` when the crane is ready. Still needed (see TODO.md, Sound effects needed):

- A heavy metal clang for each push, and a crash when a stack forms.
- The crane's whine when it's ready, and as it lifts.
- The quay's ambience under the mode.

**Callouts:** the start says `generic/biological-contaminent-identified` as a stand-in, and the completion only the
Oaks' `oak/fall`. Cargo Quay needs its own Steward lines for both.

## Display

- **Start:** the gantry cranes over the stacks of containers.
- **Completion** (`dmd/completion/cargo_quay.scene`): the start plate shakes with a white flash as the stack hits
  the water, then fades into the completion plate, and the camera tilts up from the wreck to the crane. Until
  `cargo_quay_completion.png` is made, only its playfield lights play.

## Scene

The start and completion backgrounds, by [../art/environments.md](../art/environments.md).

- **Time and light:** dusk turning to blue hour. Orange work floodlights on the crane, and their reflections in the
  wet quay. The rain and fog are behind the crane, not between it and the camera.
- **Colors:** dark slate blue, with the floodlights' orange as the accent.
- **Camera:** on the quay below the crane, looking up, by the standard camera. The crane's legs and its floodlit
  underside fill the frame, with the dark side of a container stack framing one edge. A tilt from the floodlights
  down to the wet quay and the water, which is the calm band.
- **Subject:** the gantry crane, seen large from below.
- **In the scene:** the legs and underside of a white and aluminum gantry crane, floodlights, a container stack in
  shadow, the wet quay, a glimpse of the river and a lift lock behind.
- **Start:** everything squared up and moving, the water calm. A root tip lifting a slab at the waterline.
- **Completion:** roots climbing the crane's legs and twisted through its boom, a stack toppled into the river,
  containers burst open with roots inside, the barge half sunk. The floodlights are out but one hanging from its
  cable, and the forest glows under the water.
- **Mood:** busy and automatic, then still and wrecked.

## Open questions

- Whether 5 pushes plus the crane is the right length for tier 1.
- Its insert on the city map, which has six for seven districts. Its perk is pops charging spores twice as fast,
  taken from Nimbus Promenade.

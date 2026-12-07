# Multiballs

The multiballs that aren't places: Groundswell and Heartwood. Their rules are in `DESIGN.md`.

## Groundswell

**Status:** not built.

To build:

- `GroundswellLock`, from `LiftRampStartable` in git history (`lift_ramp_startable.rs`). The Sentinels already emit `LockLit`, which nothing takes up yet. A lit lock raises the lift ramp, and the shot feeds the rear scoop. While Derailment or the Sentinels hold the ramp up, the lock waits, so their shots aren't taken as locks.
- Virtual locks until the wireform post is wired: count the lock, and let the ball carry on to the upper flipper.
- The multiball itself. The first run's super jackpot lights an extra ball.
- With real locks, the multiplayer post logic in `DESIGN.md`, using `ball_temporarily_removed_from_play` and `ball_returned_to_play`.

Where its locks come from is open, since they come from the Sentinels today (see [steward/sentinels.md](steward/sentinels.md)).

| Moment | Lighting | Sound |
|---|---|---|
| Lock lit | Lift ramp hex outer ring green | `generic/restricted-area`, `generic/skyrail-unavailable` |
| Ball locked | A pulse up the lift ramp, and a heartbeat that strengthens with each lock | `multiball/seismic-activity-alert`, a rumble |
| Start | Strobing, then a green sweep up the playfield from the roots | `multiball/seismic-event-detected`, `oak/rise` |
| Jackpot | A green wave from the shot. Speakers: the left stays city and the right grows | `multiball/seismic-damage-identified` |
| Super jackpot | A sweep up from the drops into the backbox | To record |

Display: the ground splitting and a tower toppling.

### Scene

The start background, by [art/environments.md](art/environments.md). It isn't a place on the climb, so it isn't tied to
an hour.

- **Time and light:** night. The only strong light is the forest's glow rising out of the crack.
- **Colors:** deep moss green (the mode's color) and yellow-green in the crack, the city's white in shadow around it.
- **Camera:** street level at the edge of a crack splitting a white plaza, by the standard camera. A tilt from the
  white tower leaning over to fall, down to the glowing crack where the roots heave the paving up.
- **Subject:** the crack and the roots coming through it, with the tower falling behind.
- **In the scene:** a plaza of white paving torn open and tipped up, massive oak roots, cracked white buildings at the
  edges, a tall white tower leaning, dust in the air.

## Heartwood multiball

**Status:** built.

| Moment | Lighting | Sound |
|---|---|---|
| Start | The whole playfield on a heartbeat, in time with the track | `oak/heartwood`, a heartbeat stinger |
| Jackpot | A heartbeat wave from the shot | A double thump |

The heartbeat needs the lights to follow the music's tempo. Display: as it starts, the DMD plays its plate
(`dmd/intro/heartwood.scene`): the heart beating in the hollow of an ancient oak.

Charging it at the captive ball: a sub heartbeat and a wood knock.

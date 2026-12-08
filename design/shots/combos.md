# Combos: traffic routes

**Status:** built.

The forest is learning the city's roads. A combo is a 2- or 3-shot route made in a row, and each route pays once per game.

## Today

| Route | Shots |
|---|---|
| Interchange | Dome ramp → lift ramp |
| Return trip | Lift ramp → dome ramp |
| Express line | Lift ramp → arc ramp |
| Roundabout | Right orbit → right orbit |
| Ring road | Right orbit → lift ramp |
| Cloverleaf | Dome ramp → lift ramp → dome ramp |
| **Gridlock** | Make all 6 routes |

Underpass (arc ramp → lift ramp) and Grand tour (dome ramp → right orbit → lift ramp) were dropped: the arc ramp
usually sends the ball down the wireform to the right flipper, which can't make the lift ramp, and the right orbit's
return is too fast to carry on from reliably.

- Each shot after the first must come within about 4 seconds of the one before. Time in a scoop doesn't count.
- A 3-shot route also pays any 2-shot route inside it that the player hasn't made yet.
- The lift ramp only counts with the ramp down.
- Combos run alongside modes and score in multiball too.

## Direction

To flesh out.

## Presentation

| Moment | Lighting | Sound |
|---|---|---|
| In progress | Light flows along the route toward the flipper, and the shots that continue it blink green. A speaker ring counts down the window | An engine note |
| Route made | A green surge from shot to shot along the route | A horn and a screech |
| Gridlock | All the routes light, the shots stall red and pulse, then go green | `oak/stay`, and a city-wide jam of horns |

- Still to record: a line for each route, and one for Gridlock.
- Display: a card for each route, shared by all 6.

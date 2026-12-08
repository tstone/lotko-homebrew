# The Steward

The negative progression: the city fighting back. The Steward watches the playfield through its cameras, and when the forest goes unchecked it sends the Sentinels.

1. [Surveillance](surveillance.md): the cameras come online, and the player has to keep blinding them.
2. [Sentinels](sentinels.md): if the player doesn't, the drones take over the playfield.

The Steward's look is being redone as a sleek appliance rather than a robot: see [../art/flavor.md](../art/flavor.md).

The Steward is red. Anything it does to the playfield is lit red, and red means the player can't make that shot count right now.

## Voice

The Steward's lines are generated with ElevenLabs, in the voice **"Marcus - Robotic and Confident"**. Use it for new
lines so they match the ones already in `src/assets/callouts`. Its voice breaking down as the player climbs the city is
done at runtime (`src/steward/speaking.rs`), so a new line is generated clean.

## Jokes

A few lines are jokes, told now and then (1 in 10) in place of or after a line for the same moment, so they stay a
surprise:

- *"Center drain is lit."* after *"Growth contained."* as the ball drains.
- *"I am not a Diet Coke."* after *"Camera network offline."*, when the player has blinded it.
- *"Le price… dropping."* in place of *"Warning: structural concern."* as an Apex terrace is hit.
- *"It's gonna be me."* at game start, only on April 30th.

Resuming a district from the menu starts with *"Downloading."*, and every spore burst after the first is an
*"Additional contaminant."*

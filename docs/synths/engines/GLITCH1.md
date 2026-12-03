# Glitch1

Glitch1 is a drum of six tones struck together, with an envelope of its own. It
plays kicks above all, and toms, zaps and metal. The note tunes it, and note
length does nothing. A percussion instrument offers it as Glitch1 (Voice).

| Setting | What it does |
| --- | --- |
| Mode | Normal, Bent, whose pitch starts high and falls, or Metal, whose tones push one another's pitch. |
| Source | The wave each tone goes through: Waves, Pulses, Bits or Folds. |
| Harmonics | How loud the higher tones are, and how long they last. |
| Spread | Where the six tones stand: in a harmonic series at 0, as a drumhead's at 5, clanging at 10. |
| Morph | Moves through the Source's waves. |
| Fold | Folds the sum back on itself. |
| Grain | Holds the sound for a number of steps in each cycle of the note. |
| Attack | A burst of noise at its low end, a pop in the middle and a slow start at its high end. |
| Hold, Decay | How long the hit stays full, and how long it takes to fall. |
| Curve | The fall, from a straight line to a steep one with a long tail. |
| Bend, Bend time | In Bent, how far over the note the pitch starts, and how long it takes to fall. |

## How Glitch1 Is Built

Every hit starts at the same point of its waves, so it always sounds the same.
The waves and the fold are averaged over each sample, at twice the sample rate,
so that a high note does not whistle. Its own envelope replaces Env 1 on the
Amp, which can be connected again on the Envelopes tab.

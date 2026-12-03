# Glitch Computer

Glitch Computer is a tone made by stepping a register of bits, from plain to
wild. Each tone repeats its pattern in tune with the note.

| Setting | What it does |
| --- | --- |
| Tone | Ten patterns: Square, Stumbling, Broken, Engine, Gargle, Coarse gargle, Data, Static, Coarse static and Noise. |
| Driven by | A second pattern that steps the first, or Off. |
| Grain | Holds the sound for a number of steps in each cycle of the note. |

The Mod Matrix can move all three, stepping through their choices, so that an
LFO or an envelope changes the tone within a note.

## How Glitch Computer Is Built

Each pattern is averaged over every sample at four times the sample rate, so
that its jumps stay clean at any pitch. Each tone is brought to the same
loudness, weighed as the ear weighs it, and a change of tone fades over a
millisecond.

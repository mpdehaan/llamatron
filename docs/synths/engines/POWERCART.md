# PowerCart

PowerCart is one voice of an early home console's sound chip: a Pulse of one
of four duties, a Triangle of 32 rough steps, or Noise. It plays bright leads,
round basses and the hiss and buzz of a chip's drums.

## PowerCart Settings

| Setting | What it does |
| --- | --- |
| Voice | Pulse, Triangle or Noise. Triangle has no volume on the chip, so the note alone opens and closes it. |
| Duty | How much of each cycle the Pulse is high. |
| Noise | Long, a hiss, or Short, a metallic buzz that repeats every 93 steps. |
| Pace | How often the Pulse's pitch sweeps, or held. A higher number is slower. |
| Direction | Whether the sweep goes down or up. A sweep past either end of the chip's range silences the note. |
| Step | How far each sweep goes: 1 is the farthest. |
| Channel | 1 or 2, the chip's two pulses, which sweep up very slightly differently. |
| Chip tuning | Rounds each note to the chip's own steps. High notes drift a little out of tune. Noise then plays one of the chip's 16 pitches. |
| Console tone | Adds the console's output filters, a high-pass at 90 Hz and a low-pass at 14 kHz. |
| Detune | Moves the voice by cents. |
| Fine | Moves the voice by tenths of a cent. |

Choosing PowerCart sets Env 1 to the chip's own [Chip
fall](../ENVELOPES.md#chip-fall).

[Synths](../../SYNTHS.md) lists every engine.

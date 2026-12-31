# PowerCart

PowerCart is one voice of an early home console's sound chip, for bright leads,
round basses, and chip drums.

PowerCart's suggested range, the notes it is made for, is C-2 to A#7. Notes
outside it also play.

![PowerCart on the Oscillators tile, with the CHIP and SWEEP columns](../../screenshots/osc_powercart.png)

## PowerCart Settings

| Setting | What it does |
| --- | --- |
| Voice | Pulse, Triangle or Noise |
| Duty | How wide the Pulse is |
| Noise | Long is a hiss, and Short is a metallic buzz |
| Pace | How often the Pulse's pitch sweeps. Higher is slower. It can also be held. |
| Direction | Sweeps down or up. The note stops when the sweep goes out of range. |
| Step | How far each sweep goes. 1 is the farthest. |
| Channel | 1 or 2, the chip's two pulses. They sweep up slightly differently. |
| Chip tuning | Uses the chip's own pitches, so high notes are a little out of tune. Noise has 16 pitches. |
| Console tone | Adds the console's output filters |
| Tune | Tunes it in cents, from -2400 to +2400 |
| Fine | Tunes it in tenths of a cent |

Settings that the chosen Voice does not use are gray.

PowerCart is designed to use the envelope
[Chip Steps](../envelopes/CHIP_STEPS.md).

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Pulse, Square, Thin
pulse, Pulse pluck, Triangle bass, Noise, Short noise and Falling pulse.

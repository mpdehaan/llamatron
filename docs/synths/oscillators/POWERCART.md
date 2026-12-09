# PowerCart

PowerCart is one voice of an early home console's sound chip, for bright leads,
round basses, and chip drums.

![The Oscillators tab of PowerCart](../../screenshots/oscillators_power_cart.svg)

## PowerCart Settings

| Setting | What it does |
| --- | --- |
| Voice | Pulse, Triangle or Noise. Triangle is always full volume while the note is held. |
| Duty | How wide the Pulse is |
| Noise | Long is a hiss, and Short is a metallic buzz |
| Pace | How often the Pulse's pitch sweeps. Higher is slower. It can also be held. |
| Direction | Sweeps down or up. The note stops when the sweep goes out of range. |
| Step | How far each sweep goes. 1 is the farthest. |
| Channel | 1 or 2, the chip's two pulses. They sweep up slightly differently. |
| Chip tuning | Uses the chip's own pitches, so high notes are a little out of tune. Noise has 16 pitches. |
| Console tone | Adds the console's output filters |
| Detune | Tunes it in cents |
| Fine | Tunes it in tenths of a cent |

PowerCart is designed to use the envelope
[Chip Fall](../envelopes/CHIP_FALL.md).

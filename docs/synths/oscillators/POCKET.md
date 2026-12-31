# Pocket

Pocket is one voice of a small 4-bit sound chip, for bright melodies, chirps
and zaps.

Pocket's suggested range, the notes it is made for, is C-2 to B7. Notes
outside it also play.

![Pocket on the Oscillators tile, with its voice, noise and sweep settings](../../screenshots/osc_pocket.png)

| Setting | What it does |
| --- | --- |
| Voice | Pulse, Wave or Noise |
| Duty | The Pulse's width: 12.5%, 25%, 50% or 75% |
| Wave shape | The Wave's shape: Triangle, Saw, Square, Sine or Organ |
| Noise | Long is a hiss, and Short is a metallic buzz |
| Sweep pace | How often the pitch sweeps |
| Sweep goes | Down or Up |
| Sweep step | How far each sweep goes |
| Tune | Tunes it in cents, from -2400 to +2400. A few cents make it beat against another track. |
| Fine | Tunes it in tenths of a cent |

Settings that the chosen Voice does not use are gray.

A sweep up that goes out of range stops the note. Each sweep moves the Wave
farther than the Pulse on the same note, so a sweep up can stop a high Wave note
at once, before any rise is heard. A higher Sweep step moves it less each time.

Pitches are the chip's own, and are slightly out of tune. The Pulse and the
Noise go no lower than C1, and the Wave no lower than C0. Lower notes play at
that pitch. The Noise has only the chip's own speeds, so neighboring notes can
sound the same.

Pocket is designed to use the envelope
[Chip Steps](../envelopes/CHIP_STEPS.md).

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Pulse, Square, Thin
pulse, Pulse pluck, Triangle bass, Sine lead, Noise and Falling pulse.

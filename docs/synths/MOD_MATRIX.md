# Mod Matrix

The Mod Matrix connects a source, such as an LFO, to a setting that it moves,
as patch cables do on a modular synth. There are six slots.

![The Mod Matrix tab](../screenshots/synth_matrix.svg)

| Cell | What it does |
| --- | --- |
| Source | What does the moving |
| Via | A second source that scales the first |
| Moves | The setting that moves |
| Polarity | `±` moves it both ways and is the default. `+` moves it one way. |
| Amount | How far it moves |

Move with the arrows. `ENTER` opens a list or types the Amount, and `[` and
`]` step it. The bottom edge of the box describes the slot, such as `Mod 1 to
Osc / Pitch: -30% to +30%`.

| To make | Set |
| --- | --- |
| Vibrato | Mod 1 with an LFO to `Osc / Pitch`, at a small Amount |
| A chip trill | The same with a Square shape and a large Amount |
| Brighter hard notes | Velocity to `Filter / Cutoff` |
| Slightly different notes | Per Note S&H to `Osc / Detune` |
| Vibrato only on loud notes | Mod 1 to `Osc / Pitch`, with Velocity as Via |
| Oscillator FM | Osc 1 to `Osc / Pitch`, or an LFO at Very High speed |
| Filter FM | Osc 1 to `Filter / Cutoff` |
| A pitch envelope | Env 3 to `Osc / Pitch` |

## Sources

| Source | What it is |
| --- | --- |
| Env 1 to Env 3 | The envelopes |
| Mod 1 to Mod 4 | The LFOs, or the outputs of a [Snail](LFOS.md#snail) |
| Velocity | How hard the note is played |
| Per Note S&H | A random value for each note. It cannot be a Via. |
| Osc 1 | The note's own oscillator. Asheville has Osc 1 to Osc 3. |
| MIDI CC | A controller. See [MIDI CC Sources](#midi-cc-sources). |

Sources that only rise, such as an envelope or Velocity, move from nothing to
the Amount.

## What Moves

| Choice | What it is |
| --- | --- |
| `Osc / Pitch`, `Osc / Detune`, `Osc / Fine` | Pitch. Detune moves up to a half step and Fine up to a tenth of one. |
| `Osc / Pulse Width`, `Osc / Interval` | The pulse's width, and the SID's second oscillator |
| `Filter / Cutoff`, `Filter / Resonance` | The filter |
| `Amp / Level` | Loudness |
| `Mod 1 / Rate` to `Mod 4 / Rate` | An LFO's speed |
| `Mod 2 / A` and `Mod 2 / B` | A Snail's settings |
| `FX 1 / Speed` | The speed of an effect that has one |
| `FX 1 / Low Boost`, `FX 1 / Low Atten`, `FX 1 / High Boost`, `FX 1 / Bandwidth`, `FX 1 / High Atten`, `FX 1 / Shelf` | The Program EQ's knobs, and its high cut's frequency |
| `FX 1 / Low Freq`, `FX 1 / High Freq` | The Program EQ's and the Shelf EQ's frequencies, swept between their steps |
| `FX 1 / Low Gain`, `FX 1 / High Gain` | The Shelf EQ's gains |
| `FX 1 / Tilt`, `FX 1 / Pivot` | The Tilt EQ's tilt and pivot |
| `FX 1 / Vowel` | The Pitch Shifter's vowel in Vocalize, morphing smoothly between vowels |

Asheville's oscillators have their own, such as `Osc 2 / Pitch`. Two slots
that move the same setting add together.

## LFO Rates

An LFO can change another's speed, or its own, by up to two octaves either
way. A slow sine into `Mod 1 / Rate` makes a vibrato that quickens and
relaxes. Only an LFO can move a rate, and an LFO with Key on is not moved.

## MIDI CC Sources

Choose MIDI CC as the Source or the Via to move the sound with a controller or
a pattern's CC row. A row below shows the CC's number, which is 74 by default.
Change it with `[`, `]` or `ENTER`.

To use a pattern's CC row, set the track's CC number to match, on its
[MIDI CCs tab](../TRACKS.md#midi-ccs). The CC is 0 until a value is sent.

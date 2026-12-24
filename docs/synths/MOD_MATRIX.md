# Mod Matrix

The Mod Matrix connects a source, such as an LFO, to a setting that it moves,
as patch cables do on a modular synth. There are six slots.

![The Mod Matrix tile of an instrument](../screenshots/instrument_mod_matrix.png)

The picture draws each slot as a band from its source to what it moves, wider
for a larger Amount. A slot with a Via has a ring on its band.

| Cell | What it does |
| --- | --- |
| Source | What does the moving |
| Via | A second source that scales the first |
| Moves | The setting that moves |
| Polarity | `±` moves it both ways and is the default. `+` moves it one way. |
| Amount | How far it moves |

Move with the arrows. `ENTER` opens a list or types the Amount, and `[` and
`]` step it. The line under the table describes the slot, such as `Mod 1 to
Osc (All) / Pitch: -30% to +30%`.

The lists offer what the instrument has now. When you change or remove an
envelope, a filter, the oscillators, the Amp, a modulator or an effect, a slot
stays as long as the instrument still has everything the slot names. Change a
Ladder filter to a Growl and a slot that moves `Filter / Cutoff` stays. Change
Basic to Asheville and vibrato on `Osc (All) / Pitch` goes on. Change a Drone to
a Growl and a slot that moves `Osc / Drift` goes on, though the same Amount may
move it more or less there. Change an Organ to a Drone and a slot that moves a
drawbar is emptied. `Ctrl+Z` brings back the old part and its slots together.

| To make | Set |
| --- | --- |
| Vibrato | Mod 1 with an LFO to `Osc (All) / Pitch`, at a small Amount |
| A chip trill | The same with a Square shape and a large Amount |
| Brighter hard notes | Velocity to `Filter / Cutoff` |
| Brighter accents | Accent to `Filter / Cutoff`, or Env 2 to `Filter / Cutoff` with Accent as Via |
| Slightly different notes | Per Note S&H to `Osc (All) / Detune` |
| Vibrato only on loud notes | Mod 1 to `Osc (All) / Pitch`, with Velocity as Via |
| Oscillator FM | Osc (All) to `Osc (All) / Pitch`, or an LFO at Very High speed |
| Filter FM | Osc (All) to `Filter / Cutoff` |
| A pitch envelope | Env 3 to `Osc (All) / Pitch` |

## Sources

| Source | What it is |
| --- | --- |
| Env 1 to Env 3 | The envelopes. A drum kit has none. |
| Mod 1 to Mod 4 | The LFOs, or the outputs of a [Snail](modulators/SNAIL.md) |
| Velocity | How hard the note is played |
| Accent | Whether the note is accented. See [Accent and Glide](#accent-and-glide). |
| Glide | Whether the note's step has Glide on. See [Accent and Glide](#accent-and-glide). |
| Per Note S&H | A random value for each note or drum hit. It cannot be a Via. |
| Osc (All) | The sound of all the note's own oscillators together. Drums and kits have none. |
| Osc 1 to Osc 3 | The sound of one oscillator. See [One Oscillator](#one-oscillator). |
| MIDI CC | A controller. See [MIDI CC Sources](#midi-cc-sources). |

Sources that only rise, such as an envelope, Velocity or Accent, move from
nothing to the Amount.

## Accent and Glide

Accent and Glide are each on or off for a whole note. A slot from one of them
plays at its full Amount on the notes that have it and does nothing on the
others.

| Source | The notes that have it |
| --- | --- |
| Accent | Every note of a step with [Accent](../PATTERNS.md#basic-and-timing-rows) on, the hits of a kit with Accent on, and the notes that the [Accompaniment](../generators/ACCOMPANIMENT.md) and the [Musician](../generators/MUSICIAN.md) accent |
| Glide | Every note of a step with Glide on, and of a [Timing](../generators/TIMING.md) generator's Glide steps, whether or not the synth's own Glide is on |

To brighten accents and make them no louder, set the track's Accent to 0 on
the [Track page](../TRACKS.md).

When a note slides into the next on a synth with one voice, the next note goes
on with the Accent, the Glide and the Velocity of the note that started the
slide.

Notes played on a MIDI keyboard have neither, so a slot from Accent or Glide
does nothing on them. The MIDI that llamatron sends or exports has no mark for
either, only an accent's velocity.

## What Moves

| Choice | What it is |
| --- | --- |
| `Osc (All) / Pitch`, `Osc (All) / Detune`, `Osc (All) / Fine` | The pitch of every oscillator, except on drums and kits. Detune moves up to a half step and Fine up to a tenth of one. |
| `Osc (All) / Pulse Width` | The pulse's width, on Basic, SID and Asheville |
| `Osc 1 / Pitch`, `Osc 2 / Detune` and so on | One oscillator. See [One Oscillator](#one-oscillator). |
| `Osc / Freq`, `Osc / Drift` and so on | A setting of the Oscillators tile. A slot goes on under another synth that lists the same name. |
| `Osc / Interval` | The SID's second oscillator |
| `Filter / Cutoff`, `Filter / Resonance` | The filter |
| `Amp / Level` | Loudness |
| `Mod 1 / Rate` to `Mod 4 / Rate` | An LFO's speed |
| `Mod 2 / A` and `Mod 2 / B` | A Snail's settings |
| `FX 1 / Speed` | The speed of an effect that has one |
| `FX 1 / Low Boost`, `FX 1 / Low Atten`, `FX 1 / High Boost`, `FX 1 / Bandwidth`, `FX 1 / High Atten`, `FX 1 / Shelf` | The Program EQ's knobs, and its high cut's frequency |
| `FX 1 / Low Freq`, `FX 1 / High Freq` | The Program EQ's and the Shelf EQ's frequencies, swept between their steps |
| `FX 1 / Low Gain`, `FX 1 / High Gain` | The Shelf EQ's gains |
| `FX 1 / Tilt`, `FX 1 / Pivot` | The Tilt EQ's tilt and pivot |

Two slots that move the same setting add together.

## One Oscillator

`Osc (All)` moves every oscillator of the synth. `Osc 1`, `Osc 2` and `Osc 3`
each move that oscillator and leave the others where they are.

| Synth | What it lists |
| --- | --- |
| Asheville | Osc (All), and Osc 1 to Osc 3. Each is also a source. |
| Growl, Drone | Osc (All), Osc 1 and Osc 2. Osc 1 is also a source. |
| Basic, SID, Pocket, Oh3, PowerCart, Glitch Computer, Speech | Osc (All) and Osc 1. They have one oscillator, so both do the same. |
| Glitch1, Organ, Stringy, Ultrasawrus | Osc (All) |

To change synths and go on with the same vibrato, use `Osc (All) / Pitch`. A
slot that moves `Osc 1 / Pitch` goes on from SID to Asheville, where it moves
the first of the three oscillators, and is emptied on Ultrasawrus.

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

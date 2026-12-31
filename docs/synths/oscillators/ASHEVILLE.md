# Asheville

Asheville is three analog oscillators into a ladder filter, for fat basses and
leads. The oscillators drift against each other, and the mixer growls as it is
turned up. It plays one note at a time. Asheville is designed to use the
filter [Ladder](../filters/LADDER.md).

Asheville's suggested range, the notes it is made for, is C-2 to G8. Notes
outside it also play.

![Asheville on the Oscillators tile, with OSC 1 and OSC 2 and the arrow to OSC 3](../../screenshots/osc_asheville.png)

## Oscillators

Each oscillator has these settings:

| Setting | Choices | What it does |
| --- | --- | --- |
| Speed | Audio, Low, Medium, High | Audio plays the note. The others run it as an LFO. |
| Rate | In Hz, in the range of its Speed | How fast it runs, at Low, Medium or High |
| Range | 32', 16', 8', 4', 2' | The octave. 8' plays the note as written. Osc 3 also has LO, four octaves lower. |
| Wave | Sine, Triangle, Shark tooth, Saw, Square, Wide pulse, Narrow pulse | The waveform, with the Classic model. Osc 3 has Reverse saw in place of Shark tooth. |
| Shape | 0 to 100% | With the Continuous model, sweeps from triangle to saw, square and narrow pulse |
| Tune | −2400 to +2400 cents | Tunes it. A few cents makes it beat, and a fifth or octave makes a chord. |
| Fine | −10.0 to +10.0 cents | Tunes it finely, for slow beating |
| Mix | 0% to 100% | Its level |
| Sub | −1 octave, −2 octaves | How far below the oscillator its sub is. The sub is a square wave. |
| Sub level | 0% to 100% | How loud the sub is, whatever the oscillator's Mix. It is 0% by default, which is silent. |
| On | on or off | Whether it is heard. It can still be a source in the [Mod Matrix](../MOD_MATRIX.md) when it is off. |

## Other Settings

| Setting | Choices | What it does |
| --- | --- | --- |
| Model | Classic, Continuous | Seven waves to choose from, or one Shape to sweep |
| Character | Warm, Cold Start, Worn | Warm is settled. Cold Start drifts more for half a minute. Worn beats more, and goes flat on high notes. |
| Noise | 0% to 100% | Adds white noise |
| Ring | 0% to 100% | Adds Osc 1 multiplied by Osc 2, for bells and clangs. Both must be on. To hear Ring alone, set their Mix to 0%. |
| Snap | on or off | Pulls Tune toward unisons, fifths and octaves |
| Drift | 0% to 100% | How much the oscillators wander from their tuning |
| Feedback | 0% to 100% | Feeds the mixer back into itself, for growl |

For vibrato, set Osc 3's Range to LO, turn it off, and route it to
`Osc (All) / Pitch` in the Mod Matrix. For FM, route Osc 2 to `Osc 1 / Pitch` or
to the cutoff.

Glide is described in [Voice Settings](../OSCILLATORS.md#voice-settings).

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Saw bass, Sub bass, Saw
lead, Pulse lead, Fifth lead and Pluck.

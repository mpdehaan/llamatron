# LFOs

An LFO moves a setting up and down repeatedly, such as vibrato or a filter
sweep. The Modulators tab has four modulators, and each can be an LFO or a
[Snail](#snail), which moves slowly and never repeats. Choose what they move
in the [Mod Matrix](MOD_MATRIX.md).

![The Modulators tab](../screenshots/synth_lfos.svg)

## LFO Settings

| Setting | What it does |
| --- | --- |
| On | Turns the modulator on or off. It is on by default. |
| Type | LFO or Snail |
| Shape | Sine, Triangle, Saw up, Saw down, Square, Sample & Hold or Smooth random |
| Sync | Sets the rate in beats, from 16 bars to 1/64, with dotted and triplet times. It is off by default. A bar is four quarter notes. |
| Speed | The range of the Rate, when Sync is off |
| Rate | How fast it moves, shown as `74% (5.0 Hz)` |
| Key | With Very High speed, sets the rate as a ratio to the note, from 1:4 to 8:1. 1:1 and 2:1 sound harmonic, and odd ratios sound metallic. |
| Fade in | How long the LFO takes to reach its full depth after a note starts, up to 10 seconds |
| Restart | When its cycle starts again |

| Speed | Rate | Use it for |
| --- | --- | --- |
| Low | 0.01 Hz to 1 Hz | Slow sweeps |
| Medium | 0.1 Hz to 20 Hz | Vibrato, wobble and tremolo |
| High | 1 Hz to 100 Hz | Trills and flutter |
| Very High | 20 Hz to 5 kHz | FM, AM and filter FM |

| Restart | When the cycle starts again |
| --- | --- |
| On play | When playback starts. This is the default. |
| Each note | With each note, separately for each |
| Each scene | When a scene starts |
| Never | It continues from where it stopped |

## Snail

A Snail moves slowly and unpredictably, such as a pad's brightness opening and
closing over half a minute. It has three parts. By default Slow changes about
every 20 seconds, Slower every 2 minutes and Slowest every 30 minutes.

Each part has three outputs in the Mod Matrix, such as `Mod 2 / Slow X`. X
changes sharply, Y is the smoothest, and Z is Y upside down.

| Setting | Range | What it does |
| --- | --- | --- |
| A | -100% to +100% | How long Slow stays on each side |
| B | -100% to +100% | How long Slower stays on each side |
| Slow speed | 5 s to 60 s | About how long Slow takes to cross. The default is 30 s. |
| Slower speed | 1 min to 10 min | The same for Slower. The default is 5.0 min. |
| Slowest speed | 10 min to 60 min | The same for Slowest. The default is 30 min. |
| On | on or off | Runs the Snail |

A and B can also be moved in the Mod Matrix, as `Mod 2 / A` and `Mod 2 / B`.

A Snail continues from where it was each time playback starts. A WAV export
always starts from the same place.

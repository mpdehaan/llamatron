# LFO

An LFO moves a setting up and down repeatedly, such as vibrato or a filter
sweep.

![An LFO as Mod 1](../../screenshots/modulator_lfo.png)

| Setting | What it does |
| --- | --- |
| Type | (none), LFO or Snail |
| Shape | Sine, Triangle, Saw up, Saw down, Square, Sample & Hold or Smooth random |
| Speed | The range of the Rate, when Sync is off |
| Restart | When its cycle starts again |
| Rate | How fast it moves, in Hz. A rate that you type sets the nearest one that the Speed has. |
| Fade in | How long the LFO takes to reach its full depth after a note starts, up to 10 seconds |
| Key | With Very High speed, sets the rate as a ratio to the note, from 1:4 to 8:1. 1:1 and 2:1 sound harmonic, and odd ratios sound metallic. |
| Sync | Sets the rate in beats, from 16 bars to 1/64, with dotted and triplet times. It is off by default. A bar is four quarter notes. |
| On | Turns the modulator on or off. It is on by default. |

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

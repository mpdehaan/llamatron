# Snail

A Snail moves slowly and unpredictably, such as a pad's brightness opening and
closing over half a minute. It has three parts. By default Slow changes about
every 30 seconds, Slower every 5 minutes and Slowest every 30 minutes.

![Snail as Mod 1 on the Modulators tab](../../screenshots/modulator_snail.png)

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

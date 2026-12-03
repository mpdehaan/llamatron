# Drift

A drift changes a part slowly over the whole song. It can change how loud
notes are, how often they play, their pitch, their scale and their root. A
little keeps repeated parts from sounding mechanical, and a lot makes them
wander.

![A drift's settings, version A beside version
B](../screenshots/drift_editor.svg)

## Applying the Generator

Add a drift to a chain, and add the chain to clips. Set Restart to "whole
song" for most uses. Every clip with the same drift changes at the same time.

Open `examples/by_genre/electronic/mainstreet_hoedown.yml` to hear a slight
drift in loudness.

## Settings

A drift has two versions of its settings, A and B. It starts at A and moves a
step toward B each time it triggers.

| Setting | What it does |
| --- | --- |
| Name | Renames the drift, with `ENTER` |
| Every | How often it triggers. The default is `1 bar`. |
| Steps to B | How many triggers it takes to reach B. The default is 16. |
| Direction | `forward` stays at B, `loop` starts again at A, `pendulum` goes back and forth, and `brownian` wanders. |
| Restart | When it starts over. See [Restart](../GENERATORS.md#restart). |

## Versions A and B

Left and Right choose the A or B column. `[` and `]` change the value, `ENTER`
types it or chooses from a list, and `Bksp` clears it.

| Row | What it changes |
| --- | --- |
| Vel+= | Added to every velocity |
| Prob ± | Added to every step's probability, from -100 to 100. A negative number drops notes. |
| Degree + | Moves notes along the scale, from -7 to 7 |
| Degree random | Moves notes by a random amount, up to this many steps either way |
| Scale, Scale prob | A scale to change to, and the chance of changing at each trigger |
| Root, Root prob | A root to change to, and the chance of changing at each trigger |

Between A and B, numbers are blended. A scale or root becomes more likely to be
B's as the drift gets closer to B.

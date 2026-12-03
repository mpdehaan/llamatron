# Glitch Saw

Glitch Saw is six saws, or other waves, for aggressive basses. One wave and its
low end stay whole under everything that the gauges destroy.

| Setting | What it does |
| --- | --- |
| Mode | Normal, Bent, whose pitch falls as a note starts, or Metal, whose waves push one another's pitch. |
| Source | Saw, Square, Pulse or Bits. |
| Fold-over | Pushes the wave past its edges, 1.00x to 8.00x, so that it wraps round. |
| Blur | Sets the other waves out of tune and lets them sway. |
| Shred | Turns the sound up, its middle most, into a clip. |
| Filter, Low pass | Turns the low-pass filter on, and sets where it cuts, following the note. |
| Grain | Holds the sound for a number of steps in each cycle of the note. |
| Own envelope | Uses the envelope here in place of Env 1 on the Amp. |
| Envelope | A pop, a decay, a slow start, or fully on at 10. |
| Env Mod | How far the envelope moves Fold-over, Blur, Shred and Low pass, either way. |

## How Glitch Saw Is Built

The waves and Shred run at four times the sample rate. The low end is taken
from the first wave, before anything is destroyed, and added back after. The
filter is four driven low-pass stages with a strong peak, which stop short of
sounding on their own.

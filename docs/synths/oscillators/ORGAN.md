# Organ

Organ is the tonewheel organ, for gospel and rock chords, jazz comping and
soul pads. Its nine drawbars mix the harmonics of each key, as an organist
pulls them out and pushes them in while playing.

Organ's suggested range, the notes it is made for, is C-1 to B8. Notes
outside it also play.

![Organ on the Oscillators tab, with its nine drawbars and Percussion](../../screenshots/osc_organ.png)

| Setting | What it does |
| --- | --- |
| 16' to 1' | The nine drawbars, each from 0, all the way in, to 8, all the way out, each stop about 3 dB louder. 16' sounds an octave under the key, 8' the key, 5⅓' and 2⅔' a fifth over an octave, 1⅗' a third, and 4', 2' and 1' the octaves above. Each can be moved by the [Mod Matrix](../MOD_MATRIX.md). |
| Percussion | On adds a struck, dying copy of a harmonic to each key pressed when every other key was up. Keys played legato over a held key strike none. |
| Harmonic | 2nd strikes the octave, 3rd the twelfth |
| Decay | Fast dies away in under half a second, Slow in about a second and a half |
| Volume | How loud the percussion strikes, Normal or Soft |
| Key Click | The burst and the stagger of each key's contacts as they close |
| Leakage | How much of the next wheel's tone leaks into each one, a faint halo |
| Wheel Age | How worn the wheels are. Worn low wheels carry more of a harmonic, and the wheels' levels grow a little uneven. |
| Vibrato | Off, the vibratos V1, V2 and V3, or the choruses C1, C2 and C3, which mix the vibrato with the sound unmoved |

By default the 16', 5⅓' and 8' are out and the rest in, with Percussion off,
its Harmonic on 3rd, and Vibrato off. Every key plays from one bank of 91 wheels, tuned by their
gears a little off equal temperament, so the same wheel sounds in every key
that uses it. Each key opens and closes the Amp itself, in place of Env 1, by
default. To Amp on the Envelopes tab switches Env 1 back on. A new Organ
starts with no filter. The [Rotary](../effects/ROTARY.md) effect is the
organ's usual speaker.

Organ sounds every key held, however many, so it has no Voices setting. A
pitch route in the Mod Matrix bends every key together, as the motor turning
every wheel would. The newest key's routes set the bend.

## Presets

The [Presets tab](../../INSTRUMENTS.md#presets) offers Rotary Organ (Slow),
Rotary Organ (Fast), Organ, Full organ, Percussion organ and Flute organ.

# Drone

Drone is a synth for one held note that keeps moving by itself: two to six
oscillators bending and pulling on each other through a growling band-pass
filter, a slow sweep and a run of pulses moving that filter, and a low-pass
that opens and closes on its own. Hold a note under a whole section and the
sound evolves with nothing else written. Its rough edges are its own: each
cycle of each oscillator comes out a little different, the dirt tears at the
band, no two pulses are quite alike, and every setting strays slightly over
time.

Drone's suggested range, the notes it is made for, is F0 to B6. Notes
outside it also play.

![Drone on the Oscillators tile](../../screenshots/osc_drone.png)

Drone plays one note at a time. Its settings are in groups under Glide, in the
order the sound flows: the oscillators, the swarm, the dirt and the band-pass,
the tone, the sweep and the pulses. The names of the groups are at the top of
the panel, and a click on one goes to it.

| Setting | What it does |
| --- | --- |
| Glide | How long the pitch takes to move to each new note, from 0 to 2000 ms. The pitch always glides, with no glide steps needed. |
| Shape 1, Shape 2 | Each oscillator's wave. It morphs from a triangle at 0% through a saw at 33% and a square at 67% to a narrow pulse at 100%. Osc 1 plays the note. |
| Interval | How far above Osc 1 Osc 2 plays, from -24 to +24 semitones |
| Tune | How far Osc 2 is tuned off Interval, from -2400 to +2400 cents |
| Fine | The same in tenths of a cent, from -10.0 to +10.0 |
| Balance | The mix from Osc 1 alone to Osc 2 alone |
| Tangle | How far the two oscillators bend each other's pitch, cycle by cycle, from 0 to 100%. It adds metallic, clangorous tones that are not harmonics of the note, while the note stays in tune. With more Voices the oscillators bend each other in pairs, and at 3 or 5 Voices the last one has no partner and is not bent. By default it is 0%. |
| Lean | Which oscillator Tangle bends harder. At 0 both bend alike, at -100% only Osc 1 is bent, and at +100% only Osc 2. |
| Rasp | How rough each oscillator's cycles are, from 0 to 100%. Each cycle comes out a little longer or shorter and a little louder or softer than the last, as in a hoarse voice. By default it is 20%. |
| Voices | How many oscillators play, from 2 to 6. The further ones take turns playing Osc 1's and Osc 2's wave and pitch, in pairs. More voices spread the sound wider between the speakers at the same loudness, out to both speakers at 6. |
| Tuning | Where the further pairs sit. Unison keeps them on the same pitches, spread apart by Tune and Fine. Octaves puts each further pair an octave above the last, Fifths a fifth above, and Just on the note's third and fifth harmonics. |
| Spread | How far the further oscillators stray from their pitches, from 0 to 50 cents, each by its own uneven amount, so that no two beat in step. More Spread also makes them drift further. It acts in every Tuning and has no effect at 2 Voices. |
| Pull | How hard the oscillators pull each other's timing. Low and middle settings tug the oscillators so that their beating wavers without ever settling. Toward full, neighbors near unison or a fifth apart lock together, once Rasp and Drift are turned down. With more Voices each oscillator pulls its neighbors. |
| Dirt type | The curve Dirt drives the oscillators through. Smooth rounds them off. Hard bends sharply just before full level, like a transistor driven into saturation. Rasp bends one side far sooner than the other, like a diode, and adds the most even harmonics. By default it is Hard. |
| Dirt | How hard the oscillators drive the band-pass filter, from a clean tone to a growl |
| Band | Which band-pass filter follows the dirt. Growl is the circuit of the [Growl](../filters/GROWL.md) filter, and Dirt drives it too: more Dirt pulls its ringing lower and tears it. Clean is a band-pass that stays clean however hard it is driven. By default it is Growl. |
| Freq | The band-pass filter's center, from 40 Hz to 6 kHz |
| Reso | How narrow and ringing the band is |
| Howl | A third tone at the band's frequency, pulled by the oscillators, the sound of the filter singing |
| Spacing | A second peak above Freq, up to three octaves, so that the two sound together as a vowel does. At 0 there is one peak alone. |
| Env time | How long the built-in envelope takes to rise and again to fall, from 0.3 to 45 seconds. It runs from the note's start, opening and closing the low-pass over and over, whatever the note's length. |
| Env amt | How far the envelope closes the low-pass. At 100% it closes to silence. |
| Env Lean | How much of each of the envelope's loops rises. At 50% it rises and falls alike. Lower opens quickly and closes slowly, and higher the other way about. |
| Sub | The level of a square under Osc 1. It joins after the filters, clean, in the middle. At 0 it is off. |
| Sub octave | How far under Osc 1 the sub sounds: one octave or two |
| Speed | How long one cycle of the slow sweep takes, from 0.1 seconds to 10 minutes, whatever the song's tempo. At 0 the sweep, the pulses and Evolve pause where they stand, and go on from there once Speed is above 0 again. |
| Sweep | How far the sweep moves the band each cycle. With Shape at 0%, positive values fall and negative values rise. |
| Shape | How the sweep moves: a ramp that jumps back each cycle at 0%, a smooth fall and rise at 50%, and a slow path that wanders and never repeats at 100% |
| Evolve | How far a second path, eight times slower than the sweep, moves the band, both oscillators' Shapes, and Tangle and Spacing where they are up. At 0 nothing evolves. |
| Drift | How far everything strays, slowly and never the same way twice: the oscillators' pitches, and every setting shown as a number but Interval, Voices and Pulses. A setting strays by about 1% of its range at the default 35% and 3% at 100%, the band's Freq the furthest, and a time such as Speed by a share of itself. Drift also sets each pulse a little early or late, and gives each of the envelope's loops its own length and height. A setting at 0 stays at 0. |
| Pulses | How many pulses play in each cycle of the sweep, from 1 to 16, evenly spaced. Each has its own strength. |
| Pulse amt | How far each pulse lifts the band |
| Swell | How long each pulse lasts, from a short tick at 0% to a slow rise and fall that fills the time to the next at 100% |
| Bite | How much harder each pulse drives the dirt. At 0 a pulse leaves the dirt alone. |
| Talk | How far each pulse moves the second peak up and back, so that the sound seems to say "wah" or "ya". At 0 the peaks stay where Spacing sets them. |
| Accent | Which pulses come stronger: none, or every 2nd, 3rd or 4th, counted from the note's first |

By default Osc 1 is a square and Osc 2 a triangle a fifth and 6 cents above,
with Voices at 2, Spread at 20 cents, Pull at 35%, Dirt type Hard, Band
Growl, Freq at 350 Hz, Speed at 4 seconds and Pulses at 4. Tangle, Spacing,
Evolve, Bite and Talk are at 0 and Accent at None. Each setting can be
changed on the Oscillators tile. Every one shown as a percentage, plus Tune,
Fine, Spread and Freq, can be moved by the [Mod Matrix](../MOD_MATRIX.md). It can
also move the pitch of the whole drone or of Osc 1 or Osc 2 alone. With more
Voices, 3 and 5 move with Osc 1, 4 and 6 with Osc 2, and the Sub with Osc 1.

The motion starts again with each note struck. A note starting within 30 ms
of the last one's end continues it as one held note: the sound is not struck
again and its pitch glides to the new note. So notes written end to end, even
across the passes of a pattern or into the next pattern or scene, play as one
long note, and the motion goes on unbroken. A longer rest ends the note, and
stopping the song ends it at once. Each instrument's oscillators sit a little
off one another, and every Drone is stereo.

Env 1 still opens the [Amp](../AMP.md). Turn off To Amp, under Env 1, for a
plain gate that turns the drone on with the note and off at its end. A new Drone starts
with no filter on the Filter tile, since it has filters of its own.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Drone, Clean drone,
Rough drone, Low drone, Pulsing drone, Talking drone, Slow drone and Chord
drone.

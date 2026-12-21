# Drone

Drone is a synth for one held note that keeps moving by itself: two to six
oscillators pulling on each other through a growling band-pass filter, a slow
sweep and a rhythmic pulse moving that filter, and a low-pass that opens and
closes on its own. Hold a note under a whole section and the sound evolves
with nothing else written. Its rough edges are its own: each cycle of each
oscillator comes out a little different, the dirt tears at the band, and
every setting strays slightly over time.

Drone's suggested range, the notes it is made for, is F1 to B7. Notes
outside it also play.

Its Mode is Drone, the only mode so far. Drone plays one note at a time. Its
settings stand in five columns in the order the sound flows, read left to
right and then down. The oscillators, the swarm, and the dirt and the
band-pass stand on the first row. The tone and the motion stand on the second.

| Setting | What it does |
| --- | --- |
| Mode | Drone, the only choice so far |
| Glide | How long the pitch takes to move to each new note, from 0 to 2000 ms. The pitch always glides, with no glide steps needed. |
| DroneGate | On by default. A note starting within 30 ms of the last one's end continues it as one held note. The sound is not struck again and its pitch glides to the new note. A longer rest ends the note, and stopping the song ends it at once. |
| Osc 1, Osc 2 | Each oscillator's wave: Square, Triangle or Saw. Osc 1 plays the note. |
| Interval | How far above Osc 1 Osc 2 plays, from -24 to +24 semitones |
| Detune | How far Osc 2 is tuned off Interval, from -50 to +50 cents |
| Balance | The mix from Osc 1 alone to Osc 2 alone |
| Cross mod | How far Osc 2 bends Osc 1's pitch, cycle by cycle, from 0 to 100%. It adds metallic, clangorous tones that are not harmonics of the note. Each of Osc 1's oscillators is bent by the Osc 2 beside it. By default it is 0%. |
| Rasp | How rough each oscillator's cycles are, from 0 to 100%. Each cycle comes out a little longer or shorter and a little louder or softer than the last, as in a hoarse voice. By default it is 20%. |
| Voices | How many oscillators play, from 2 to 6. The further ones take turns playing Osc 1's and Osc 2's wave and pitch, in pairs. More voices spread the sound wider between the speakers at the same loudness, out to both speakers at 6. |
| Tuning | Where the further pairs sit. Unison keeps them on the same pitches, spread apart by Detune. Octaves puts each further pair an octave above the last, Fifths a fifth above, and Just on the note's third and fifth harmonics. |
| Spread | How far the further oscillators stray from their pitches, from 0 to 50 cents, each by its own uneven amount, so that no two beat in step. More Spread also makes them drift further. It acts in every Tuning and has no effect at 2 Voices. |
| Pull | How hard the oscillators pull each other's timing. Low and middle settings tug the oscillators so that their beating wavers without ever settling. Toward full, neighbors near unison or a fifth apart lock together, once Rasp and Parameter drift are turned down. With more Voices each oscillator pulls its neighbors. |
| Dirt type | The curve Dirt drives the oscillators through. Smooth rounds them off. Hard bends sharply just before full level, like a transistor driven into saturation. Rasp bends one side far sooner than the other, like a diode, and adds the most even harmonics. By default it is Hard. |
| Dirt | How hard the oscillators drive the band-pass filter, from a clean tone to a growl |
| Band | Which band-pass filter follows the dirt. Growl is the circuit of the [Growl](../filters/GROWL.md) filter, and Dirt drives it too: more Dirt pulls its ringing lower and tears it. Clean is a band-pass that stays clean however hard it is driven. By default it is Growl. |
| Freq | The band-pass filter's center, from 40 Hz to 6 kHz |
| Reso | How narrow and ringing the band is |
| Howl | A third tone at the band's frequency, pulled by the two oscillators, the sound of the filter singing |
| Env time | How long the built-in envelope takes to rise and again to fall, from 0.3 to 45 seconds. It runs from the note's start, opening and closing the low-pass over and over, whatever the note's length. |
| Env amt | How far the envelope closes the low-pass. At 100% it closes to silence, and at the default 50% it never falls silent. |
| Sub | A square one or two octaves under Osc 1, or Off |
| Sub level | The sub's level. It joins after the filters, clean, in the middle. |
| Speed | How long one cycle of the slow saw sweep takes, from 0.1 to 60 seconds, whatever the song's tempo. At 0 the motion pauses. |
| Pulse | How many pulses play in each saw cycle: x2, x4, x8 or x16 |
| Sweep | How far the saw moves the band each cycle. Positive values fall, negative values rise. |
| Pulse amt | How far each pulse lifts the band |
| Slide | Once each saw cycle the pulse turns into its own inverse. Slide sets how slowly it crossfades, from at once to half a cycle. |
| Pitch drift | How far the oscillators' pitches drift, slowly and never the same way twice. At 0 the pitches hold. |
| Parameter drift | How far every other setting shown as a number strays, slowly and each its own way, so that nothing stays exactly where it was set: about 1% of its range at the default 35%, 3% at 100%. The band's Freq drifts the furthest. A time such as Speed strays by a share of itself. At 0 nothing but the pitches drifts. Choices never drift. |

By default Osc 1 is a square and Osc 2 a triangle a fifth and 6 cents above,
with Voices at 2, Spread at 20 cents, Pull at 35%, Dirt type Hard, Band
Growl, Freq at 350 Hz, Speed at 4 seconds and Pulse at x4. Each setting can
be changed on the Oscillators tab. Every one shown as a percentage but Cross
mod, Rasp and Parameter drift, plus Detune and Freq, can be moved by the
[Mod Matrix](../MOD_MATRIX.md).

The motion starts again with each note struck. With DroneGate on, notes
written end to end, even across the passes of a pattern or into the next
pattern or scene, play as one long note, so the motion goes on unbroken. Each
instrument's oscillators sit a little off one another, and every Drone is
stereo.

Env 1 still opens the [Amp](../AMP.md). Set Env 1 to none for a plain gate
that turns the drone on with the note and off at its end. A new Drone starts
with no filter on the Filter tab, since it has filters of its own.

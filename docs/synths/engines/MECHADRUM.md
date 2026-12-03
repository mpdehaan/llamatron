# MechaDrum

MechaDrum is a drum machine of fifteen drums, chosen by its Machine: Kick,
Hard Kick, Held Kick, Synth Kick, Snare, Gated Snare, Clap, Even Clap, Rim,
Clipped Rim, Hats, Cowbell, Acoustic Tom, Triangle Tom and Karplus Drum. Each
is shaped by the same five knobs, Pitch, Decay, Color, Shape and
Sweep, which each drum reads in its own way. The note tunes the drum in half
steps from middle C, and a harder hit is brighter. A drum cuts its own last
hit unless Overlap is on, and drums of one Choke group cut each other, as a
closed hat cuts an open one. Only a percussion instrument offers it, as
MechaDrum (Voice).

![The Oscillators tab of MechaDrum](../../screenshots/synth_mechadrum.svg)

## How MechaDrum Is Built

When a note arrives, the whole hit is rendered at once, on the thread that
reads the notes, never in the audio callback, and kept, so the next hit of the
same drum at the same settings is replayed. Its noise comes from a random
source seeded by what the hit is, so a replay and a WAV export match to the
sample. Every hit
ends alike: a high-pass filter takes out any offset, a fade ends it where it
falls silent, and a gain sets its loudest moment to the same peak.

The recipes follow the circuits of classic drum machines:

- **Kick**: a sine whose pitch starts high and sweeps down, by Sweep, decaying
  by Decay; Color adds a click, a short burst of filtered noise and a couple
  of harmonics, and Shape drives it into a soft clipper for punch. With
  Color, Shape and Sweep at 0 and a long Decay it is a pure sine kick; a
  little Sweep gives it a thump at the start.
- **Hard Kick**: a sine held at full for a moment, by Shape, before it decays,
  with a steep pitch sweep, a click and a burst of noise, clipped hard.
- **Held Kick**: a rounded triangle swept down, held flat by Shape, then
  falling faster and faster until it stops. Sweep is how long the pitch takes
  to fall, and Color adds a ringing click and a dull burst of noise.
- **Synth Kick**: a wave that morphs, by Color, from a sine through a triangle
  towards a square, by adding odd harmonics, its pitch swept down over several
  octaves while a low-pass filter falls with it, its coefficients moved every
  few samples and its state kept.
- **Snare**: two triangle tones a little apart, bumped up in pitch at the
  start, under a rattle of high-passed noise with a snap at its start; Shape
  balances the tones against the rattle, and Color brightens the rattle.
- **Gated Snare**: two rounded triangles bent by Sweep, under noise that holds
  and then stops as a gate does, by Decay; Shape balances the two, and Color
  brightens the noise.
- **Clap**: several short bursts of noise a few milliseconds apart, each
  slightly late at random, then a tail, all
  through a band-pass filter; Color sets how many bursts there are and how
  close.
- **Even Clap**: four bright bursts at set moments, Color setting how far
  apart, and a dark tail that swells in, by Shape.
- **Rim**: two sines in a clashing ratio, the high one fading faster, with a
  click, driven by Shape.
- **Clipped Rim**: three tones into a hard clip, driven by Shape, whose
  clipping is the crack, then a high-pass filter. Color raises the upper two.
- **Hats**: six square waves at clashing, unrelated pitches, added and mixed
  with noise by Color, through band-pass and high-pass filters. The squares
  are left naive, a little aliased, as in the original circuit.
- **Cowbell**: two squares through a band-pass, as the original's two-tone
  circuit.
- **Acoustic Tom**: a physical model of a struck circular drum head. Its modes
  ring at the ratios the zeros of the Bessel functions give, those a strike
  at that place can ring; Shape sets where it is
  struck, from the center to the edge, and Color with the velocity how hard
  the mallet is, a hard mallet's short contact ringing the high modes. Each
  mode fades faster the higher it is, the head's tension glides down after a
  hard hit, and the shell adds its noise.
- **Triangle Tom**: three rounded triangles locked together, the lowest
  swelling in. Shape makes them nearly square as they begin, Sweep is how far
  the pitch falls, and Color adds noise.
- **Karplus Drum**: the Karplus and Strong waveguide drum. A burst of noise
  circulates in a delay line one period of the note long; on each pass, each
  sample is averaged with its neighbor, which dulls and fades it, and its
  sign is flipped at random, by Shape, which
  turns a plucked string into a drum. Color brightens the burst and the
  averaging, and Sweep drops the pitch at the start by squeezing the line.

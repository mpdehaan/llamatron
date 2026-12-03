# Oscillators

The Oscillators tab holds the raw tone that the filter, the envelopes and the
effects shape. Its Type chooses which oscillator it holds, so an engine's
oscillator can be given to another engine's envelopes and filter. Each
engine's page says how its oscillator is made. The Voice settings, on the
Engine tab, are described at the end of this page.

## Basic

![The Oscillators tab of Basic](../screenshots/synth_basic.svg)

[Basic](engines/BASIC.md) describes it.

## Asheville

![The Oscillators tab of Asheville](../screenshots/synth_asheville.svg)

[Asheville](engines/ASHEVILLE.md) describes it.

## SID

![The Oscillators tab of SID](../screenshots/synth_sid.svg)

[SID](engines/SID.md) describes it.

## Pocket

![The Oscillators tab of Pocket](../screenshots/synth_pocket.svg)

[Pocket](engines/POCKET.md) describes it.

## Oh3

![The Oscillators tab of Oh3](../screenshots/synth_oh3.svg)

[Oh3](engines/OH3.md) describes it.

## MechaDrum

![The Oscillators tab of MechaDrum](../screenshots/synth_mechadrum.svg)

[MechaDrum](engines/MECHADRUM.md) describes it.

## Voice Settings

Voices, how many notes sound at once, from 1 to 8, stands beside Type at the
top of the Oscillators tab. It starts at the Type's own: one for Asheville,
SID, Pocket and Oh3, which are monosynths, and four for Basic; choosing a Type
brings it back to that Type's own. A drum, such as MechaDrum, shows no Voices,
since each hit sounds on its own. The Engine tab of a Synth instrument
holds the rest of what is the whole instrument's: Glide, on unless switched
off, whether the instrument slides into a glided step; Glide time, how long a
note takes to slide; Glide shape; and, on an instrument of more than one
voice, Filter, Per note, each note its own filter as on a polysynth, or
Shared, one filter moved by the newest note, as on a paraphonic synth.

| Glide shape | How the pitch moves |
| --- | --- |
| fixed log | Fast at first, then settling, as a circuit's capacitor does. |
| fixed linear | In a straight line, over the Glide time whatever the distance. |
| linear | In a straight line, the Glide time for each octave, so that a wide leap takes longer. |

An instrument of one voice slides only where two notes overlap: a note that
starts while the last is still held slides to its pitch over the Glide time,
restarting neither its amp envelope nor its filter's, on every engine. With
Glide off, every note is struck afresh and the pattern's glided steps are
ignored. Notes that only touch, one ending as the next starts, never slide. A
step's Glide switch on the pattern makes a note run into the next, so the
pattern says which notes slide and Glide time says how fast. An instrument of
several voices plays an overlapping note on a voice of its own. An
instrument of one voice given a chord plays its lowest note, as a monosynth's
low-note priority does.

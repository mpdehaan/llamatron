# Oscillators

The oscillator makes the raw tone that the filter, envelopes and effects
shape. Choose one with Type on the Oscillators tab. [Synths](../SYNTHS.md)
lists them all.

## Basic

![The Oscillators tab of Basic](../screenshots/synth_basic.svg)

See [Basic](engines/BASIC.md).

## Asheville

![The Oscillators tab of Asheville](../screenshots/synth_asheville.svg)

See [Asheville](engines/ASHEVILLE.md).

## SID

![The Oscillators tab of SID](../screenshots/synth_sid.svg)

See [SID](engines/SID.md).

## Pocket

![The Oscillators tab of Pocket](../screenshots/synth_pocket.svg)

See [Pocket](engines/POCKET.md).

## Oh3

![The Oscillators tab of Oh3](../screenshots/synth_oh3.svg)

See [Oh3](engines/OH3.md).

## MechaDrum

![The Oscillators tab of MechaDrum](../screenshots/synth_mechadrum.svg)

See [MechaDrum](engines/MECHADRUM.md).

## Voice Settings

| Setting | Tab | What it does |
| --- | --- | --- |
| Mixer No. | Instrument Settings | Which of the four submixers the instrument plays into, from 1 to 4. The default is 1. |
| Pan | Instrument Settings | Where the instrument is between the speakers. 0% is left, 50% is the center and the default, and 100% is right. |
| Voices | Oscillators | How many notes sound at once, from 1 to 8. Choosing a Type sets it to that synth's default, which is one for SID and Pocket, and four for Basic. Asheville and Oh3 always play one note at a time and do not have it, nor do drums. |
| Glide | Oscillators | Slides between notes, and plays the track's glide steps. It shows only when the synth plays one note at a time. Glitch Computer, Glitch Drum, Pocket, PowerCart and SID have no Glide. It is off by default, and the glide steps are then ignored. |
| Glide time | Oscillators | How long a slide takes |
| Glide shape | Oscillators | How the pitch moves. See below. |
| Filter | Instrument Settings | With more than one voice, "Per note" gives each note its own filter. "Shared" uses one filter, moved by the newest note. |

| Glide shape | How the pitch moves |
| --- | --- |
| fixed log | Quickly at first, then slowly |
| fixed linear | Evenly, in the Glide time |
| linear | Evenly, in the Glide time for each octave. Wide leaps take longer. |

A synth with one voice slides when notes overlap, and does not restart its
envelopes. Use the Glide row in a pattern to overlap notes. Notes that only
touch do not slide. When Glide is off, every note starts fresh. A chord plays
only its lowest note.

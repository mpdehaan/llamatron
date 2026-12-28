# Oscillators

The oscillator makes the raw tone that the filter, envelopes and effects
shape. Click the name at the right of the Oscillators tile to choose one. It
changes the oscillators alone. Type above the tiles loads a whole sound.
[Synthesizers](../SYNTHS.md) lists them all.

![The Oscillators tile of an instrument](../screenshots/instrument_oscillators.png)

## Asheville

Three oscillators and a ladder filter. See [Asheville](oscillators/ASHEVILLE.md).

## Basic

One plain oscillator. See [Basic](oscillators/BASIC.md).

## Drone

A held note that keeps moving by itself. See [Drone](oscillators/DRONE.md).

## Glitch Computer

Digital tones from patterns of bits. See
[Glitch Computer](oscillators/GLITCH_COMPUTER.md).

## Glitch1

Six tones struck together or one after another, for kicks, toms, rolls and
metal. See [Glitch1](oscillators/GLITCH1.md).

## Growl

Two raw analog oscillators that drive the filter hard. See
[Growl](oscillators/GROWL.md).

## Guitar

A clean electric guitar, each note on a string and a fret. See
[Guitar](oscillators/GUITAR.md).

## MechaDrum

A drum machine of eight drums. MechaDrum (Voice) plays one drum on a drum
voice track. See [MechaDrum](oscillators/MECHADRUM.md).

## MechaDrum Kit

MechaDrum (Kit) plays a whole kit on a drum kit track. See
[MechaDrum Kit](oscillators/MECHADRUM.md#mechadrum-kit).

## Oh3

An acid bass. See [Oh3](oscillators/OH3.md).

## Organ

The tonewheel organ and its drawbars. See [Organ](oscillators/ORGAN.md).

## Pocket

A 4-bit chip's pulse, drawn wave and noise. See [Pocket](oscillators/POCKET.md).

## PowerCart

An early home console's pulse, triangle and noise. See
[PowerCart](oscillators/POWERCART.md).

## SID

An 8-bit sound chip's voice. See [SID](oscillators/SID.md).

## Speech

Words said one line each time a pattern plays, in a talking toy's voice or a
formant synthesizer's. See [Speech](oscillators/SPEECH.md).

## Stringy

The 1970s divide-down string ensemble. See [Stringy](oscillators/STRINGY.md).

## Ultrasawrus

Up to 64 stacked saws in stereo. See [Ultrasawrus](oscillators/ULTRASAWRUS.md).

## Voice Settings

| Setting | Tile | What it does |
| --- | --- | --- |
| Voices | Oscillators | How many notes sound at once, from 1 to 8. Choosing a type sets it to that synth's default, which is one for SID and Pocket, and four for Basic. Asheville, Oh3, Drone and Growl always play one note at a time and do not have it, nor do drums. Stringy and Organ sound every key held and do not have it. Guitar plays a note on each of its six strings and does not have it. |
| Glide | Oscillators | Slides between notes, and plays the track's glide steps. It shows only when the synth plays one note at a time. Glitch Computer, Glitch1, Guitar, Pocket, PowerCart and SID have no Glide. Drone has a Glide of its own, described on its page. On Growl, Glide moves Osc 1 alone. It is off by default, and the glide steps are then ignored. Speech, which plays one voice, shows Pitch glide in its place, the time its voice takes to slide to each note's pitch. |
| Glide time | Oscillators | How long a slide takes |
| Glide shape | Oscillators | How the pitch moves. See below. |
| Filter | Filter | With more than one voice, "Per note" gives each note its own filter. "Shared" uses one filter, moved by the newest note. |

| Glide shape | How the pitch moves |
| --- | --- |
| fixed log | Quickly at first, then slowly |
| fixed linear | Evenly, in the Glide time |
| linear | Evenly, in the Glide time for each octave. Wide leaps take longer. |

A synth with one voice slides when notes overlap, and does not restart its
envelopes. Use the Glide row in a pattern to overlap notes. Notes that only
touch do not slide. When Glide is off, every note starts fresh. A chord plays
only its lowest note.

# Oscillators

The oscillator makes the raw tone that the filter, envelopes and effects
shape. Choose one with Type on the Oscillators tab.
[Synthesizers](../SYNTHS.md) lists them all.

![The Oscillators tab](../screenshots/synth_oscillators.svg)

## Basic

![The Oscillators tab of Basic](../screenshots/oscillators_basic.svg)

One plain oscillator. See [Basic](oscillators/BASIC.md).

## Oh3

![The Oscillators tab of Oh3](../screenshots/oscillators_oh3.svg)

An acid bass. See [Oh3](oscillators/OH3.md).

## Asheville

![The Oscillators tab of Asheville](../screenshots/oscillators_asheville.svg)

Three oscillators and a ladder filter. See [Asheville](oscillators/ASHEVILLE.md).

## Ultrasawrus

![The Oscillators tab of Ultrasawrus](../screenshots/oscillators_ultrasawrus.svg)

Up to 64 stacked saws in stereo. See [Ultrasawrus](oscillators/ULTRASAWRUS.md).

## Stringy

![The Oscillators tab of Stringy](../screenshots/oscillators_stringy.svg)

The 1970s divide-down string ensemble. See [Stringy](oscillators/STRINGY.md).

## Organ

![The Oscillators tab of Organ](../screenshots/oscillators_organ.svg)

The tonewheel organ and its drawbars. See [Organ](oscillators/ORGAN.md).

## SID

![The Oscillators tab of SID](../screenshots/oscillators_sid.svg)

An 8-bit sound chip's voice. See [SID](oscillators/SID.md).

## Pocket

![The Oscillators tab of Pocket](../screenshots/oscillators_pocket.svg)

A 4-bit chip's pulse, drawn wave and noise. See [Pocket](oscillators/POCKET.md).

## PowerCart

![The Oscillators tab of PowerCart](../screenshots/oscillators_power_cart.svg)

An early home console's pulse, triangle and noise. See
[PowerCart](oscillators/POWERCART.md).

## Glitch Computer

![The Oscillators tab of Glitch Computer](../screenshots/oscillators_glitch_computer.svg)

Digital tones from patterns of bits. See
[Glitch Computer](oscillators/GLITCH_COMPUTER.md).

## MechaDrum

![The Oscillators tab of MechaDrum, one drum](../screenshots/oscillators_drum.svg)

A drum machine of eight drums. MechaDrum (Voice) plays one drum on a Drum
track. See [MechaDrum](oscillators/MECHADRUM.md).

## MechaDrum Kit

![The Oscillators tab of MechaDrum, a whole kit](../screenshots/oscillators_kit.svg)

MechaDrum (Kit) plays a whole kit on a drum kit track. See
[MechaDrum Kit](oscillators/MECHADRUM.md#mechadrum-kit).

## Glitch1

![The Oscillators tab of Glitch1](../screenshots/oscillators_glitch_drum.svg)

Six tones struck together, for kicks, toms and metal. See
[Glitch1](oscillators/GLITCH1.md).

## Voice Settings

| Setting | Tab | What it does |
| --- | --- | --- |
| Mixer No. | Instrument Settings | Which of the four submixers the instrument plays into, from 1 to 4. The default is 1. |
| Pan | Instrument Settings | Where the instrument is between the speakers. 0% is left, 50% is the center and the default, and 100% is right. |
| Voices | Oscillators | How many notes sound at once, from 1 to 8. Choosing a Type sets it to that synth's default, which is one for SID and Pocket, and four for Basic. Asheville and Oh3 always play one note at a time and do not have it, nor do drums. Stringy and Organ sound every key held and do not have it. |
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

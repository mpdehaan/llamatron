# Synthesizers

llamatron has built-in synths that need no DAW, hardware or SoundFont.
Llamatron's synthesizers have a semi-modular architecture, made of parts that
can be swapped, so an acid bass can play through a ladder filter, or a chip
sound through a vactrol envelope.

## Choosing a Synth

On Arrange, press `ENTER` on the lower half of a track's header to open its
Instrument page. Set Engine to Synth on the Instrument Settings
tab. On the Oscillators tab, choose a synth with Type.

![The Oscillators tab of an instrument](screenshots/instrument_oscillators.png)

Choosing a synth changes only the oscillators. The envelopes, the filter, the
Amp and the effects stay as they are. A part still as a new instrument starts
it follows the synth, so that a new Stringy starts with its Chorus. A synth's
page names the envelope or the filter it is designed to use.

To load a synth with a whole sound, use the
[Presets](INSTRUMENTS.md#presets) tab.

## Synths

These play notes, for leads, basses, pads and chords.

| Kind | Synths |
| --- | --- |
| Basic | [Basic](synths/oscillators/BASIC.md), one plain oscillator |
| Analog Mono | [Asheville](synths/oscillators/ASHEVILLE.md), three oscillators and a ladder filter, and [Oh3](synths/oscillators/OH3.md), an acid bass, and [Growl](synths/oscillators/GROWL.md), two raw oscillators that drive the filter hard |
| Analog Poly | [Ultrasawrus](synths/oscillators/ULTRASAWRUS.md), stacked saws |
| Drones | [Drone](synths/oscillators/DRONE.md), a held note that keeps moving by itself |
| Keyboards | [Organ](synths/oscillators/ORGAN.md), the tonewheel organ, and [Stringy](synths/oscillators/STRINGY.md), the divide-down string ensemble |
| Chip | [SID](synths/oscillators/SID.md), [Pocket](synths/oscillators/POCKET.md) and [PowerCart](synths/oscillators/POWERCART.md) |
| Noise and Glitch | [Glitch Computer](synths/oscillators/GLITCH_COMPUTER.md) |
| Voice | [Speech](synths/oscillators/SPEECH.md), words said one line each time a pattern plays |

These play drums. One whose name ends in (Voice) plays one drum on a drum
voice track, and the note tunes it. One whose name ends in (Kit) plays a whole
kit on a drum kit track.

| Kind | Synths |
| --- | --- |
| Classic | [MechaDrum](synths/oscillators/MECHADRUM.md), a drum machine |
| Noise | [Glitch1](synths/oscillators/GLITCH1.md), six tones struck together or one after another |

## Tabs

| Tab | What it controls |
| --- | --- |
| [Presets](INSTRUMENTS.md#presets) | A whole sound, loaded at once |
| [Oscillators](synths/OSCILLATORS.md) | The raw tone |
| [Envelopes](synths/ENVELOPES.md) | How a note rises and falls |
| [Filter](synths/FILTERS.md) | Darker or brighter |
| [Amp](synths/AMP.md) | Loudness, and the instrument's Volume |
| [FX](synths/EFFECTS.md) | Four effects in order |
| [Modulators](synths/MODULATORS.md) | LFOs and slow random movement |
| [Mod Matrix](synths/MOD_MATRIX.md) | What moves what |

`[` and `]` change a gauge, and `ENTER` types its value. A gauge can also be
dragged with the mouse, and with `Shift` it moves a tenth as far.

## How a Voice Is Wired

Each note goes through the oscillator, the filter and the amp. The notes are
then added together and go through the effects.

By default, Env 1 opens the amp, Env 2 moves the filter, and velocity changes
loudness. Change these on the Envelopes tab, and add more connections in the
Mod Matrix.

## How the Sound Is Made

The sound plays through the computer's default audio output, unless
`--sound-output` chooses another
([Starting llamatron](GETTING_STARTED.md#starting-llamatron)). llamatron is
used mostly on macOS, so sound problems on Linux or Windows are most likely in
the sound card's driver.

If the output goes away while something plays, such as headphones unplugged,
playing stops and a dialog says so. Play again to hear it from the output the
computer uses now.

Very loud sounds are limited to protect ears and speakers. A mix that stays far
too loud silences the output, and the message above the page says so. `Ctrl+T` silences
everything and brings the output back.

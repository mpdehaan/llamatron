# Synthesizers

llamatron has built-in synths that need no DAW, hardware or SoundFont.
Llamatron's synthesizers have a semi-modular architecture, made of parts that
can be swapped, so an acid bass can play through a ladder filter, or a chip
sound through a low-pass gate.

## Choosing a Synth

On Arrange, press `ENTER` on a track's name, then `I` for its instrument. Set
Engine to Synth on the Instrument Settings tab. On the Oscillators tab, choose
a synth with Type.

![The instrument page, the cursor on the Engine field](screenshots/synth_engine_field.svg)

Choosing a synth changes only the oscillators. The envelopes, the filter, the
Amp and the effects stay as they are. A part still as a new instrument starts
it follows the synth, so that a new Stringy starts with its Chorus. A synth's page names the envelope or the
filter it is designed to use.

## Synths

These play notes, for leads, basses, pads and chords.

| Kind | Synths |
| --- | --- |
| Basic | [Basic](synths/oscillators/BASIC.md), one plain oscillator |
| Analog Mono | [Oh3](synths/oscillators/OH3.md), an acid bass, and [Asheville](synths/oscillators/ASHEVILLE.md), three oscillators and a ladder filter |
| Analog Poly | [Ultrasawrus](synths/oscillators/ULTRASAWRUS.md), stacked saws |
| Keyboards | [Stringy](synths/oscillators/STRINGY.md), the divide-down string ensemble, and [Organ](synths/oscillators/ORGAN.md), the tonewheel organ |
| Chip | [SID](synths/oscillators/SID.md), [Pocket](synths/oscillators/POCKET.md) and [PowerCart](synths/oscillators/POWERCART.md) |
| Noise and Glitch | [Glitch Computer](synths/oscillators/GLITCH_COMPUTER.md) |

These play drums. One whose name ends in (Voice) plays one drum on a Drum
(Single Voice) track, and the note tunes it. One whose name ends in (Kit) plays
a whole kit on a Kit track.

| Kind | Synths |
| --- | --- |
| Classic | [MechaDrum](synths/oscillators/MECHADRUM.md), a drum machine |
| Noise | [Glitch1](synths/oscillators/GLITCH1.md), six tones struck together |

## Tabs

| Tab | What it controls |
| --- | --- |
| [Oscillators](synths/OSCILLATORS.md) | The raw tone |
| [Envelopes](synths/ENVELOPES.md) | How a note rises and falls |
| [Filter](synths/FILTERS.md) | Darker or brighter |
| [Amp](synths/AMP.md) | Loudness, and the instrument's Volume |
| [FX](synths/EFFECTS.md) | Four effects in order |
| [Modulators](synths/MODULATORS.md) | LFOs and slow random movement |
| [Mod Matrix](synths/MOD_MATRIX.md) | What moves what |

`[` and `]` change a gauge, and `ENTER` types its value.

## How a Voice Is Wired

Each note goes through the oscillator, the filter and the amp. The notes are
then added together and go through the effects.

By default, Env 1 opens the amp, Env 2 moves the filter, and velocity changes
loudness. Change these on the Envelopes tab, and add more connections in the
Mod Matrix.

## How the Sound Is Made

The sound plays through the computer's default audio output. llamatron is used
mostly on macOS, so sound problems on Linux or Windows are most likely in the
sound card's driver.

How busy the synths are shows beside the clock while a song plays
([Playback Lights](PLAYING_LIVE.md#playback-lights)).

Very loud sounds are limited to protect ears and speakers. `Ctrl+T` silences
everything.

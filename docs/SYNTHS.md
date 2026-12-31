# Synthesizers

llamatron has its own synthesizers and drum machines built in, so a song can
be written, played and exported with nothing else: no DAW, no hardware and no
sample library. There is a synth for most jobs, from an acid bass and a
tonewheel organ to a string ensemble, a guitar and the sound chips of old
computers and consoles, and each comes with presets, so a finished sound is
one choice away.

For those who want to go further, the synths are semi-modular. Each one is built
from the same kinds of parts, an oscillator section, a filter, an amp,
envelopes, modulators and effects, and any part can be exchanged for another
type. An acid bass can play through another kind of filter, or a chip
sound can be shaped by the envelope of a low-pass gate, which makes sounds
that none of the original instruments could make.

## Choosing a Synth

A track plays a built-in synth when its Engine is Synth, which is what a new
track starts with. On the track's page, **Type** chooses the synth and
**Preset** one of its finished sounds ([Presets](INSTRUMENTS.md#presets)).

![An instrument on a built-in synth, with a tile for each part of its sound](screenshots/instrument_oscillators.png)

To exchange one part and keep the rest, choose another type on that part's
tile. The filter can change from a multimode filter to a ladder filter, for
example, while the oscillators, the envelopes and the effects stay exactly as
they are.

## Synths

These synths play notes, for leads, basses, pads and chords.

| Synth | What it is |
| --- | --- |
| [Asheville](synths/oscillators/ASHEVILLE.md) | Three oscillators and a ladder filter |
| [Basic](synths/oscillators/BASIC.md) | One plain oscillator |
| [Drone](synths/oscillators/DRONE.md) | A held note that keeps moving by itself |
| [Glitch Computer](synths/oscillators/GLITCH_COMPUTER.md) | Digital tones from patterns of bits |
| [Growl](synths/oscillators/GROWL.md) | Two raw analog oscillators that drive the filter hard |
| [Guitar](synths/oscillators/GUITAR.md) | An electric guitar or bass, each note on a string and a fret |
| [Oh3](synths/oscillators/OH3.md) | An acid bass |
| [Organ](synths/oscillators/ORGAN.md) | The tonewheel organ and its drawbars |
| [Pocket](synths/oscillators/POCKET.md) | A 4-bit chip's pulse, drawn wave and noise |
| [PowerCart](synths/oscillators/POWERCART.md) | An early home console's pulse, triangle and noise |
| [SID](synths/oscillators/SID.md) | An 8-bit sound chip's voice |
| [Speech](synths/oscillators/SPEECH.md) | A voice that says words |
| [Stringy](synths/oscillators/STRINGY.md) | The 1970s divide-down string ensemble |
| [Ultrasawrus](synths/oscillators/ULTRASAWRUS.md) | Up to 64 stacked saws in stereo |

These play drums, in the two forms that drum tracks have: a
type whose name ends in (Voice) plays one drum on a drum voice track, where
the note tunes it, and a type whose name ends in (Kit) plays a whole kit on
a drum kit track.

| Synth | What it is |
| --- | --- |
| [MechaDrum](synths/oscillators/MECHADRUM.md) | A drum machine of eight drums, as one drum or a whole kit |
| [Glitch1](synths/oscillators/GLITCH1.md) | Six tones struck together or one after another, for kicks, toms, rolls and metal |

## Tiles

Each part of a sound has a tile on the track's page, and clicking a tile shows
that part's settings. For those new to synthesis, this table is also the
order to think in: the oscillators make a tone, the filter and the amp shape
it, the envelopes and modulators move those over time, and the effects treat
the result.

| Tile | What it controls |
| --- | --- |
| [Oscillators](synths/OSCILLATORS.md) | The raw tone |
| [Filter](synths/FILTERS.md) | Darker or brighter |
| [Amp](synths/AMP.md) | How loud each note is |
| [Env 1 (amp), Env 2 (filter), Env 3](synths/ENVELOPES.md) | How a note rises and falls |
| [Modulators](synths/MODULATORS.md) | LFOs and slow random movement |
| [Mod Matrix](synths/MOD_MATRIX.md) | What moves what |
| [FX 1 to FX 4](synths/EFFECTS.md) | Four effects in order |
| [Output](INSTRUMENTS.md#output) | Volume, Pan and the submixer |

A drum kit has one tile for each of its drums in place of the oscillators and
the envelopes.

Hold `Shift` while dragging a setting to move it a tenth as far, for fine
changes.

## How a Voice Is Wired

Every note that a synth plays has its own oscillators, filter and amp, so in a
chord each note opens and fades by itself. The notes are then added together,
and the sum goes through the four effects, which is why a reverb or a drive
treats the chord as a whole.

A synth works without any wiring: Env 1 opens the amp, Env 2 moves
the filter, and a harder velocity plays louder. The first two can be
turned off, with To Amp under Env 1 and To Filter under Env 2, and anything
further, such as vibrato from a modulator or an envelope that bends the
pitch, is a connection added in the
[Mod Matrix](synths/MOD_MATRIX.md).

## How the Sound Is Made

The built-in synths are worked out by llamatron itself as the song plays, and
come out of the output chosen in the Global window
([Audio Output](MODEL.md#audio-output)).

> [!NOTE]
> Very loud sounds are limited, to protect ears and speakers. A mix that stays
> far too loud silences the output, and a message says so. `Ctrl+T` silences
> everything and brings the output back. Then turn the mix down.

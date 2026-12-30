# Synthesizers

llamatron has built-in synths that need no DAW, hardware or SoundFont.
Llamatron's synthesizers have a semi-modular architecture, made of parts that
can be swapped, so an acid bass can play through a ladder filter, or a chip
sound through a vactrol envelope.

## Choosing a Synth

On Arrange, press `ENTER` on a track's header, then click the instrument on the
line over the page to open the Instrument page. Set Engine to Synth. Type and
Preset beside it load a whole sound, as [Presets](INSTRUMENTS.md#presets) says.

![An instrument on a built-in synth, with the tile of each part of its sound](screenshots/instrument_oscillators.png)

To swap the oscillators alone, click their type, the name at the right of the
Oscillators tile, and choose another in the list that opens under it.
The envelopes, the filter, the Amp and the effects stay as they are. A part that
is still as it is in a new instrument follows the synth, so that a new Stringy
starts with its Chorus. A synth's page names the envelope or the filter it is
designed to use. Every other tile has a type of its own in the same way, but the
Mod Matrix, Output and the drums of a kit, so any of them can be swapped while
the rest stays.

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

## Tiles

Each part of the sound has a tile, with its name, its type and pictures of what
it does. The settings of the tile chosen are in the panel under the tiles. A
filter, a reverb and a drum of a kit have one more picture there, beside their
settings. The top bar of the panel is dark, and so is the
bar of the tile that it belongs to.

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

A drum kit has one tile with the hits of its twelve drums in place of the
oscillators and the envelopes. Choose a hit to change that drum.

`Tab` and `Shift+Tab`, Left and Right, or a click choose a tile. `ENTER` on a
tile, or a click on its type, opens the list of its types. Down enters its
settings, and Up from the tiles reaches Engine, Type and Preset, with the page's
buttons to their right. The [Guitar](synths/oscillators/GUITAR.md#settings) has
its settings on two tabs, whose names are at the top of the panel: the same keys
go to each of them before the next tile. A picture follows the settings it shows
as you change them. A modulator is drawn pale until the Mod Matrix uses it, and
so are Env 1 with To Amp off and Env 2 with To Filter off. An effect slot with
no effect is pale with a `+`.

While the instrument sounds, the filter's curve follows the cutoff, a point moves
along Env 2 and Env 3, and a band of the Mod Matrix is brighter while its source
is high. They show the newest note, and stop when it ends.

A part with several groups of settings, such as Drone's oscillators, has their
names at the top of the panel. A click on a name goes to that group, and so do
the arrows.

`[` and `]` change a gauge, and `ENTER` types its value. A gauge can also be
dragged with the mouse, and with `Shift` it moves a tenth as far.

## How a Voice Is Wired

Each note goes through the oscillator, the filter and the amp. The notes are
then added together and go through the effects.

By default, Env 1 opens the amp, Env 2 moves the filter, and velocity changes
loudness. Change these with To Amp under Env 1 and To Filter under
Env 2, and add more connections in the Mod Matrix.

## How the Sound Is Made

The sound plays through the output chosen in the Global window, the
computer's default until one is chosen. See
[Audio Output](MODEL.md#audio-output). llamatron is used mostly on macOS, so
sound problems on Linux or Windows are most likely in the sound card's driver.

If the output goes away while something plays, such as headphones unplugged,
playing stops and a dialog says so. Play again to hear it from the computer's
default output.

Very loud sounds are limited to protect ears and speakers. A mix that stays far
too loud silences the output, and a message over the page says so. `Ctrl+T` silences
everything and brings the output back.

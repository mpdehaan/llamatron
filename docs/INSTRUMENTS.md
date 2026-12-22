# Instruments

The instrument settings on a track control what sounds are played when notes
are received. The Engine setting chooses between the built-in synths, General
MIDI sounds played by FluidSynth, and a MIDI device.

## Opening the Settings

On Arrange, put the cursor on the lower half of a track's header, the half with
the symbol of the track's kind, and press `ENTER` or double click it. The
track's Instrument page opens, with the instrument's settings. The path above
the page names the track after the llama, such as `INSTRUMENT: chords`.

![The Instrument Settings tab of a track's instrument](screenshots/instrument_settings.png)

| Key | What it does |
| --- | --- |
| `L` | Listens to the preview pattern, over and over, until `L` is pressed again |
| `P` | Opens the [preview pattern](#preview-pattern) in the pattern editor, or on Speech the [preview words](#preview-words) |
| `K` | Opens the [Keyswitch Map](#keyswitch-map) |
| `R` | Resets the part of a synth under the cursor to how its Type starts. On Envelopes, FX, Modulators and Mod Matrix, resets the one envelope, effect, modulator or route. On a MechaDrum kit, resets one voice. |

## Engine

Engine, at the top of the Instrument Settings tab, chooses what makes the sound. The
settings the chosen Engine adds stand in a column to the right, under the
Engine's name. Changing Engine keeps the settings of the others, so it can be
changed back.

| Engine | What it plays |
| --- | --- |
| Off | Nothing |
| MIDI | A hardware synthesizer, a software synthesizer or a DAW |
| Sampled (FluidSynth) | General MIDI sounds, through [FluidSynth](FLUIDSYNTH.md) |
| Synth | One of the [built-in synths](SYNTHS.md), which adds eight more tabs |
| Use from other track | Another track's instrument settings |

By default, a new melodic track uses Synth with the Basic oscillators. A new
drum track uses Synth with MechaDrum, the drum machine, set to a kick drum on a
drum voice track and to a kit on a drum kit track.

### Use From Other Track

Several tracks can share one set of instrument settings. Choose the other
track with the Track field. A change to that track's instrument changes every
track that uses it.

Only the settings are shared. On a built-in synth, each track has its own
voices, filter and effects, so one track's notes do not cut off another's. On
FluidSynth, each track has its own channel. On MIDI, the tracks use the same
device and channel.

### MIDI

| Setting | What it does |
| --- | --- |
| Device | The MIDI port to send to. `Bksp` sets none. |
| Channel | The MIDI channel, from 1 to 16. |
| Keyswitch lead | How many milliseconds before its note a keyswitch is sent, from 0 to 500. The default is 0. |
| Latency | How many milliseconds early notes are sent, from 0 to 500, for a device that is slow to sound. The default is 0. |
| Glide | Plays the track's glide steps, running each glided note on into the next so that a synthesizer with portamento slides. It is off by default, and the glide steps are then ignored. |

When you play while nothing plays, the music starts after the largest Latency
of the song's instruments, so that the first notes on the slowest device are
in time with the rest.

If the port is not connected, a dialog says how many tracks need it when the
set opens. The set remembers the port and uses it when it is connected again.

### FluidSynth Instruments

A FluidSynth instrument's Instrument Settings tab holds where its sound goes:

| Setting | What it does |
| --- | --- |
| Mixer No. | Which of the four [submixers](MIXERS.md) the instrument plays into, from 1 to 4. The default is 1. |
| Pan | Where the sound is between the speakers. 0% is left, 50% is the center and the default, and 100% is right. |

Its Voice tab holds the sound it plays:

![The Voice tab of a FluidSynth instrument](screenshots/fluidsynth_voice.png)

| Setting | What it does |
| --- | --- |
| GM sound | Which of General MIDI's 128 sounds to play. By default, choosing Sampled (FluidSynth) sets it to 1, the Acoustic Grand Piano. A drum instrument plays the drum channel and has no GM sound. `ENTER` opens the sounds' picker. In the picker, `L` plays the sound under the cursor once, a run up and down C major in eighth notes from the C below middle C. `L` again, a move, a choice or `ESC` stops it. `Bksp` sets none. |
| Channel | Chosen automatically. Drum tracks use channel 10 and its drum kit. |

Its FX tab has the same four effect slots a built-in synth has (see
[Effects](synths/EFFECTS.md)). Its sound plays through them before it reaches
its submixer.

FluidSynth can be used on at most 15 melodic tracks. Muted tracks are not
counted. Past that, choosing Sampled (FluidSynth) or unmuting a muted track
that uses it opens the dialog FluidSynth Limit Reached, and nothing changes.
Muting another melodic track on FluidSynth, or changing its Engine, makes room
for one more. There is no limit on drum tracks.

## Presets

On a built-in synth, the Presets tab loads a finished sound to play or to
change.

![The Presets tab of a track's instrument](screenshots/instrument_presets.png)

| Setting | What it does |
| --- | --- |
| Type | The synth whose presets are offered. It opens on the synth the track plays now. |
| Preset | The sound. Each synth's page lists its presets, the plain sound first. |

Play a MIDI keyboard to hear the preset chosen, with its effects, or press `L`
to listen to it over and over. The track goes on with its own sound until
Apply, under the tab, is clicked or `ENTER` is pressed on it.

Apply replaces the oscillators, the envelopes, the filter, the Amp with its
Volume, the effects, the modulators and the Mod Matrix. The track's volume, pan
and patterns and the Keyswitch Map stay as they are.

Before Apply, `Ctrl+Z` on the tab puts your last choice back and `Ctrl+Y` makes
it again. After Apply, one `Ctrl+Z` brings the old sound back.

A drum voice track is offered single drums, and a drum kit track whole kits.

## Preview Pattern

`L` on the Instrument page plays a short preview pattern, for designing the
sound before there is any music. By default it is a run up and down C major
from middle C. For a synth made for chords it is the chords C, F, G and C. For
a drum it is a hit on each quarter note, and for a kit it is a beat. Edits are
heard while Listen plays. Listen is refused when the Engine is Off.

`P` on the Instrument page, or the Preview pattern button under it or in the
top bar, opens the preview pattern in the pattern editor, to write it as any
pattern is written. There `L` plays it through the instrument, and `ESC` goes
back to the Instrument page.

The buttons under the Instrument page are Preview pattern, or Preview words on
Speech, Keyswitch map, Listen and Stop. On the [Presets](#presets) tab Apply
stands in their place. A track set to Use from other track has no sound of its
own, so it offers none of them.

### Preview Words

A [Speech](synths/oscillators/SPEECH.md) instrument has preview words in place
of a preview pattern. `P`, or the Preview words button, asks for them in a box,
a line to each row, written as a pattern's Words are. `L` and the keys of a
MIDI keyboard say them, on the [Presets](#presets) tab too. By default they are
"danger danger will robinson". Cleared, they say nothing.

## Keyswitches

A keyswitch is a note, usually very low, that tells a sample library how to
play, such as sustain or pizzicato. The Keyswitch Map gives ten of them names
and notes, in slots 0 to 9. A pattern's Keyswitch row then chooses slots for
each step ([Patterns](PATTERNS.md)), so one pattern works with any library.

### Keyswitch Map

The Keyswitch Map names each slot and gives it a note, such as `C0 (24)` with
its MIDI number. A slot with no note sends nothing, and shows `(none)`.

Press `K` on the Instrument page, or the Keyswitch map button under it, to
open the map of the instrument the track plays through.

| Key | What it does |
| --- | --- |
| Up, Down | Move over the ten slots, and down to OK and Cancel |
| Left, Right | Move between a slot's name and its note, or between the buttons |
| `N` | Types the slot's name in a box. `ENTER` takes the name, and `ESC` drops it. |
| `ENTER` | Opens the note picker on the slot. There Left and Right move a semitone, Up and Down an octave, and `ENTER` takes the note. |
| `Bksp` | Empties the slot |
| OK | Writes the map |
| Cancel, `ESC` | Leaves the map as it was |

A click puts the cursor on a slot's name or note, and a double click opens it.

### How Keyswitches Play

A keyswitch starts with its step's note, or earlier by the Keyswitch lead, and
lasts as long as the note is written. Transpose, scales and generators do not
change it, and its velocity is always 100.

Keyswitches are sent to MIDI ports, and to the MIDI and Ableton Live exports.
They are not sent to FluidSynth, or included in General MIDI and WAV exports.

# Instruments

The instrument settings on a track control what sounds are played when notes
are received. The Engine setting chooses between the built-in synths, General
MIDI sounds played by FluidSynth, and a MIDI device.

## Opening the Settings

On Arrange, press `ENTER` on a track's name, then `I` for the Instrument side.

![An instrument's settings, playing through
FluidSynth](screenshots/instrument_editor.svg)

| Key | What it does |
| --- | --- |
| `I` | Goes to the Track side |
| `P` | Opens the preview pattern, for trying out the sound |
| `L` | Listens to the preview pattern, over and over, until `L` is pressed again |
| `K` | Opens the [Keyswitch Map](#keyswitch-map) |
| `R` | Resets the part of a synth under the cursor to how its Type starts. On Envelopes, FX, Modulators and Mod Matrix, resets the one envelope, effect, modulator or route. On a MechaDrum kit, resets one voice. |

See [Settings Pages](GETTING_STARTED.md#settings-pages) for the other keys.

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
| Synth | One of the [built-in synths](SYNTHS.md), which adds seven more tabs |
| Use from other track | Another track's instrument settings |

By default, a new Normal track uses Synth with the Basic oscillators. A new
drum track uses Synth with MechaDrum, the drum machine, set to a kick drum on a
Drum (Single Voice) track and to a kit on a Kit track.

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

If the port is not connected, a dialog says so when the set opens. The set
remembers the port and uses it when it is connected again.

### FluidSynth Instruments

A FluidSynth instrument's Instrument Settings tab holds where its sound goes:

| Setting | What it does |
| --- | --- |
| Mixer No. | Which of the four [submixers](MIXERS.md) the instrument plays into, from 1 to 4. The default is 1. |
| Pan | Where the sound is between the speakers. 0% is left, 50% is the center and the default, and 100% is right. |

Its Voice tab holds the sound it plays:

| Setting | What it does |
| --- | --- |
| GM sound | Which of General MIDI's 128 sounds to play. By default, choosing Sampled (FluidSynth) sets it to 1, the Acoustic Grand Piano. A drum instrument plays the drum channel and has no GM sound. `ENTER` opens them in sixteen families. `Space` or `ENTER` opens a family, `/` searches, and `L` plays the sound under the cursor when FluidSynth is installed. `Bksp` sets none. |
| Channel | Chosen automatically. Drum tracks use channel 10 and its drum kit. |

Its FX tab has the same two effect slots a built-in synth has (see
[Effects](synths/EFFECTS.md)). Its sound plays through them before it reaches
its submixer.

A song can have at most 15 unmuted Normal tracks on FluidSynth. Past that,
Sampled (FluidSynth) is dim and cannot be chosen, and a muted track that uses
it cannot be unmuted. There is no limit on drum tracks.

## Settings

The Instrument Settings tab controls how hard notes play.

| Setting | What it does |
| --- | --- |
| Default velocity | The velocity of a step that has none of its own, from 1 to 127. The default is 127. The track can set its own. |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. The default is `+0`. The track's Accent is added to it ([Tracks](TRACKS.md)). |
| Velocity | How loud the instrument plays, from 0% to 200%. The default is 100%. It combines with the velocity of the track, the scene and the clip. |

## Preview Pattern

Press `P` to write a short pattern for designing the sound, before there is
any music. It does not appear in any list of patterns, and any note can be
used.

By default it is a run up and down C major from middle C. For a synth made for
chords it is the chords C, F, G and C. For a drum it is a hit on each quarter
note, and for a kit it is a beat. Press `O` to load another pattern of the same
kind over it. The preview then plays in that pattern's scale. Edits are heard
while Listen plays. Listen is refused when the Engine is Off.

## Keyswitches

A keyswitch is a note, usually very low, that tells a sample library how to
play, such as sustain or pizzicato. The Keyswitch Map gives ten of them names
and notes, in slots 0 to 9. A pattern's Keyswitch row then chooses slots for
each step ([Patterns](PATTERNS.md)), so one pattern works with any library.

### Keyswitch Map

Press `K` on the Instrument side.

| Key | What it does |
| --- | --- |
| Up, Down | Move between slots, and to the OK and CANCEL buttons |
| Left, Right | Move between the slot's name and its note |
| `N` | Names the slot |
| `ENTER` | Edits the name or note, or presses a button |
| `Bksp` | Empties the slot |
| `O` | Accepts the changes |
| `ESC` | Cancels them |

A note is shown as `C0 (24)`, with its MIDI number. A slot with no note sends
nothing.

### Note Picker

Left and Right choose a key, and Up and Down choose an octave. `ENTER` accepts
and `ESC` cancels.

### How Keyswitches Play

A keyswitch starts with its step's note, or earlier by the Keyswitch lead, and
lasts as long as the note is written. Transpose, scales and generators do not
change it, and its velocity is always 100.

Keyswitches are sent to MIDI ports, and to the MIDI and Ableton Live exports.
They are not sent to FluidSynth, or included in General MIDI and WAV exports.

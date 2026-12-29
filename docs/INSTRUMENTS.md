# Instruments

The instrument settings on a track control what sounds are played when notes
are received. The Engine setting chooses between the built-in synths, General
MIDI sounds played by FluidSynth, and a MIDI device.

## Opening the Settings

On Arrange, put the cursor on the lower half of a track's header, the half with
the symbol of the track's kind, and press `ENTER` or double click it. The
track's Instrument page opens, with the instrument's settings. The line over
the page shows the instrument, and at its left the track, which opens the Track
page.

![The Instrument page of a track that plays a built-in synth](screenshots/instrument_settings.png)

| Key | What it does |
| --- | --- |
| `L` | Listens to the preview pattern, over and over, until `L` is pressed again. With a drum of a kit chosen, plays that drum once. |
| `P` | Opens the [preview pattern](#preview-pattern) in the pattern editor, or on Speech the [preview words](#preview-words) |
| `K` | Opens the [Keyswitch Map](#keyswitch-map) |
| `R` | Resets the part that the cursor is in to how its type starts: the oscillators, the filter, the amp, or one envelope, effect, modulator, route or drum. On Volume, resets Volume alone. It asks first. |

## Engine

Engine, at the top of the page, chooses what makes the sound. The settings of the
chosen Engine are under it. Changing Engine does not change the settings of the
others, so it can be changed back.

| Engine | What it plays |
| --- | --- |
| Off | Nothing |
| MIDI | A hardware synthesizer, a software synthesizer or a DAW |
| Sampled (FluidSynth) | General MIDI sounds, through [FluidSynth](FLUIDSYNTH.md) |
| Synth | One of the [built-in synths](SYNTHS.md), with a tile for each part of its sound |
| Plugin (VST3) | A VST3 synth installed on the computer, macOS only (see [Plugin Instruments](#plugin-instruments)) |
| Use from other track | Another track's instrument |

By default, a new melodic track uses Synth with the Basic oscillators. A new
drum track uses Synth with MechaDrum, the drum machine, set to a kick drum on a
drum voice track and to a kit on a drum kit track.

### Use From Other Track

Several tracks can play one instrument. Choose the other track with the Track
field. A change to that track's instrument changes every track that uses it.

The tracks only send their notes to that instrument, and it plays them
together, whether it is a built-in synth, FluidSynth, a plugin or a MIDI
device. A plugin is loaded once, however many tracks use it. On a synth that
plays one note at a time, a new note from either track cuts off the other's.
Where two tracks play the same note, it ends when the last one lets go.

Mute, Solo, Transpose and Velocity are each track's own. A fade on one track
fades the whole instrument, the notes of the other tracks included. Where the
instrument is a [Guitar](synths/oscillators/GUITAR.md), its playing style is
its own track's: a track that uses it turns on an
[Accompaniment](generators/ACCOMPANIMENT.md) of its own.

### MIDI

| Setting | What it does |
| --- | --- |
| Device | The synthesizer or DAW to play, one of the devices that you have saved. `Bksp` sets none. The fields under it, from Name to Gain, are the device's own: its MIDI port and channel, its latency and its audio input ([Hardware Synths](HARDWARE_SYNTHS.md)). |
| Keyswitch lead | How many milliseconds before its note a keyswitch is sent, from 0 to 500. The default is 0. |
| Glide | Plays the track's glide steps, running each glided note on into the next so that a synthesizer with portamento slides. It is off by default, and the glide steps are then ignored. |

When you play while nothing plays, the music starts after the largest Latency
of the song's devices, so that the first notes on the slowest device are
in time with the rest.

A device with an audio input has four effect slots and an [Output](#output)
too, and one track at a time plays a device: give a second track
[Use from other track](#use-from-other-track).

If the device's port is not connected, a dialog says how many tracks need it
when the set opens. It is used again when it is connected.

### FluidSynth Instruments

A FluidSynth instrument has a tile for its voice, its four effects and its
[Output](#output). The FLUIDSYNTH tile shows the settings that choose the sound
it plays inside the tile, and nothing shows under the tiles while it is chosen:

![The FLUIDSYNTH tile of a FluidSynth instrument](screenshots/fluidsynth_sound.png)

| Setting | What it does |
| --- | --- |
| GM sound | Which of General MIDI's 128 sounds to play. By default, choosing Sampled (FluidSynth) sets it to 1, the Acoustic Grand Piano. A drum instrument plays the drum channel and has no GM sound. `ENTER` opens the sounds' picker. In the picker, `L` plays the sound under the cursor once, a run up and down C major in eighth notes from the C below middle C. `L` again, a move, a choice or `ESC` stops it. `Bksp` sets none. |
| Channel | Chosen automatically. Drum tracks use channel 10 and its drum kit. |

It has the same four effect slots a built-in synth has (see
[Effects](synths/EFFECTS.md)). Its sound plays through them before it reaches
its submixer.

FluidSynth can be used on at most 15 melodic tracks. Muted tracks are not
counted. Past that, choosing Sampled (FluidSynth) or unmuting a muted track
that uses it opens the dialog FluidSynth Limit Reached, and nothing changes.
Muting another melodic track on FluidSynth, or changing its Engine, makes room
for one more. There is no limit on drum tracks.

### Plugin Instruments

Plugin (VST3) plays the track through a VST3 synth installed on the computer, in its
own window, with llamatron's effects and mixers after it.

> [!NOTE]
> Plugin (VST3) is offered on macOS only: on Windows and Linux the Engine field does
> not offer it. MIDI, FluidSynth and the built-in synths work on every system.

![The Plugin tile of a plugin instrument](screenshots/plugin_tile.png)

| Setting | What it does |
| --- | --- |
| Plugin | Which VST3 synth plays. `ENTER` opens a picker of every plugin in `/Library/Audio/Plug-Ins/VST3` and `~/Library/Audio/Plug-Ins/VST3`, by its folder's name (`Surge XT.vst3` is Surge XT), in order by name; typing narrows it. A plugin known to be an effect is left out. A plugin the set names that this computer does not have shows as "Surge XT (not installed)", and the track is silent. |

After you pick a plugin, the Plugin field shows its name. While the plugin
loads, a mark turns inside Open and in place of the track's light on Arrange,
and the track plays through its old instrument. You can pick another plugin
meanwhile. Once the plugin has loaded, the track plays through it and the
plugin's own window opens; Undo takes the pick back. A plugin that turns out to
be an effect is refused on the status line, and the Plugin field goes back to
what it was; so is a plugin that cannot be loaded, as "Plugin cannot be loaded
(Surge XT)".

A plugin built only for Intel Macs also plays on a Mac with Apple Silicon. It
needs Rosetta, Apple's program that runs Intel programs. Without Rosetta, the
status line says so, as "Surge XT requires Rosetta", and nothing changes.

If you press Play while a plugin instrument or a
[plugin effect](synths/EFFECTS.md#plugin-vst3) of the song is still loading,
as after you open a set, the song starts once it has loaded. Until then the
scene that will start shows on Arrange that it is
[waiting to start](ARRANGE.md#lights). The song starts without
a plugin that cannot be loaded, and without one that has not loaded after 30
seconds. Stop ends the wait.

Open, under the Plugin field in the Plugin tile, can be pressed once the plugin
has loaded. `Down` from the Plugin field goes to it, and `ENTER` or a click
presses it. It opens the plugin's own window, outside
llamatron's window, titled with the track's name and the plugin's, such as
"bass: Surge XT". Change the plugin's sound there. While the window is open,
Open brings it to the front. Closing the window leaves
the plugin loaded and sounding, and Open opens it again at any time. Each
change you make in the window is saved with the set: it makes the set unsaved,
so quitting asks whether to save. Undo and Redo do not change the plugin's own
settings. Undo of the pick takes the plugin off the track, and Redo puts it
back with its sound as you last left it.

A plugin instrument has a tile for the plugin, its four effects and its
[Output](#output). The Plugin tile, at the top, shows the Plugin field and Open
inside it, and nothing shows under the tiles while it is chosen. Its sound plays through the four [Effects](synths/EFFECTS.md)
slots, then into its submixer, as a FluidSynth instrument's does. An effect
slot of any instrument can also play a VST3 effect: see
[Plugin (VST3)](synths/EFFECTS.md#plugin-vst3). A plugin's
own delay is made up for automatically, so it plays in time with the other
tracks, live and in a WAV export. llamatron sends a plugin its notes, the
controllers and pitch bend; it sends no program change and no polyphonic
pressure. For what each export does with a plugin track, see
[Export Contents](EXPORTING.md#export-contents).

## Output

Output is the last tile of a built-in synth, of a FluidSynth instrument and of a
plugin instrument. On a
built-in synth, its picture shows how loud the instrument is from low sounds to
high ones while it plays, and after that a pale outline of what it last played.

| Setting | What it does |
| --- | --- |
| Mixer No. | Which of the four [submixers](MIXERS.md) the instrument plays into, from 1 to 4. The default is 1. |
| Pan | Where the sound is between the speakers. 0% is left, 50% is the center and the default, and 100% is right. |
| Volume | How loud the whole instrument is, after its effects, from 0% to 150%. The default is 90%. On a FluidSynth or plugin instrument, 100% is the level FluidSynth or the plugin plays at. |

## Presets

On a built-in synth, Type and Preset beside Engine load a finished sound to play
or to change.

| Setting | What it does |
| --- | --- |
| Type | The synth that the track plays. Choosing another loads its first preset, a plain sound. |
| Preset | The whole sound. Each synth's page lists its presets, the plain sound first. It is blank once you change any setting of the sound. |

A preset loads at once. Press `L` and step through the presets with `[` and `]`
to hear each through the preview pattern, or play a MIDI keyboard.

A preset replaces the oscillators, the envelopes, the filter, the Amp, the
effects, the modulators, the Mod Matrix and Volume. Mixer No., Pan, the track's
patterns and the Keyswitch Map stay as they are.

One `Ctrl+Z` gives back the sound from before you stepped through the presets,
with everything you had changed in it.

To change one part of a sound and leave the rest, choose another type on that
part's tile (see [Synthesizers](SYNTHS.md#choosing-a-synth)).

A drum voice track is offered single drums, and a drum kit track whole kits.

## Preview Pattern

`L` on the Instrument page plays a short preview pattern, for designing the
sound before there is any music. By default it is a run up and down C major
from middle C. For a synth made for chords it is the chords C, F, G and C. For
a drum it is a hit on each quarter note, and for a kit it is a beat. Edits are
heard while it plays. Nothing plays when the Engine is Off.

Play at the top plays the preview pattern too, on an instrument opened from its
track's header. On an instrument reached from a clip, Play plays the clip over
and over, and `L` the preview pattern.

With a drum of a kit chosen, `L` plays that drum alone, once for each press. To
hear the beat, choose another tile, such as Output.

`P` on the Instrument page, or the Preview pattern button at its top, opens
the preview pattern in the pattern editor, to write it as any
pattern is written. There `L` plays it through the instrument, and `ESC` goes
back to the Instrument page.

The buttons beside Engine are Preview pattern, or Preview words on Speech, and
Keyswitch map. A track set to Use from other track has no
sound of its own, so it offers none of them.

### Preview Words

A [Speech](synths/oscillators/SPEECH.md) instrument has preview words in place
of a preview pattern. `P`, or the Preview words button, asks for them in a box,
a line to each row, written as a pattern's Words are. `L` and the keys of a
MIDI keyboard say them. By default they are "danger danger will robinson".
Cleared, they say nothing.

## Keyswitches

A keyswitch is a note, usually very low, that tells a sample library how to
play, such as sustain or pizzicato. The Keyswitch Map gives ten of them names
and notes, in slots 0 to 9. A pattern's Keyswitch row then chooses slots for
each step ([Patterns](PATTERNS.md)), so one pattern works with any library.

### Keyswitch Map

The Keyswitch Map names each slot and gives it a note, such as `C0 (24)` with
its MIDI number. A slot with no note sends nothing, and shows `(none)`.

Press `K` on the Instrument page, or the Keyswitch map button at its top, to
open the map of the instrument the track plays through.

A built-in synth whose oscillators have ways of playing a note of their own,
as the [Guitar](synths/oscillators/GUITAR.md#techniques) does, starts with its
map filled in: one of them a slot, in order, on MIDI notes 0 to 9. The set
saves the map only once you change it, and another oscillator type shows its
own map, or an empty one.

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

Keyswitches go to tracks on a MIDI device, on the device's port and
channel, and to tracks on a VST3 plugin, as the song plays and as Listen
plays. The MIDI and Ableton Live exports include those of tracks on a MIDI
device or a VST3 plugin, and the WAV export plays a plugin track's through its
plugin. They are not sent to FluidSynth, or included in General MIDI exports.
A built-in synth's keyswitch slots choose its techniques, such as the Guitar's
Palm mute, and its keyswitch notes are neither sent anywhere nor exported,
since another instrument would read them differently.

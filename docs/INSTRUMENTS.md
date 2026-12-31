# Instruments

Every track has an instrument, which is what turns its notes into sound.
llamatron comes with a family of synthesizers and drum machines of its own,
and most songs need nothing else, but a track is not limited to them. It can
just as well play one of General MIDI's sampled sounds, for a piano or a
string section, a VST3 plugin, or a hardware synth whose sound comes back
into the song through an audio interface. Whichever it is, the part is
written and arranged in exactly
the same way, so a song can freely combine all four.

## Opening the Settings

A track's instrument is on the track's page: double click the track's header
on Arrange, or press `ENTER` on it. The first line of that page holds the
settings of the [track itself](TRACKS.md#track-page), and everything under it
is the instrument.

![The page of a track that plays a built-in synth](screenshots/instrument_settings.png)

While a sound is being worked on, `L` plays it over and over, so that
each change is heard as it is made. A MIDI keyboard plays the instrument too
([MIDI Input](MIDI_INPUT.md)).

## Engine

The setting Engine chooses which kind of instrument the track plays.

| Engine | What it plays |
| --- | --- |
| Synth | One of the [built-in synths](SYNTHS.md). This is the default. |
| Sampled (FluidSynth) | General MIDI sounds, through [FluidSynth](FLUIDSYNTH.md) |
| Plugin (VST3) | A VST3 synth installed on the computer. Mac only. See [Plugin Instruments](#plugin-instruments). |
| MIDI | A hardware synth, whose sound can come back into llamatron through an audio interface and play through the track's effects. Also a DAW or another program. Mac only. See [MIDI](#midi). |
| Use from other track | Another track's instrument. See [Use From Other Track](#use-from-other-track). |
| Off | Nothing |

Each engine keeps its own settings when another is chosen, so a part can be
tried on a plugin and go back to its synth without losing the synth's sound.

## Presets

The quickest way to a good sound on a built-in synth is a preset. Type chooses
the synth and Preset one of its finished sounds, and from there as much or as
little can be changed as the song needs.

| Setting | What it does |
| --- | --- |
| Type | The synth that the track plays |
| Preset | A finished sound of that synth. It goes blank once the sound is changed. |

To audition presets, press `L` so that the instrument keeps playing, and step
through them with `[` and `]`. If none of them is better, one `Ctrl+Z` gives
back the sound that the track had before.

A preset replaces the whole sound, but it leaves Mixer No., Pan and the
Keyswitch Map alone, since those are about the track's place in the song and
not about the sound. To change only one part of a sound, such as
its filter, choose another type on that part's tile instead
([Synthesizers](SYNTHS.md#choosing-a-synth)), and if an experiment goes wrong,
`R` sets the part that the cursor is in back to how it started.

## Output

Every instrument that llamatron makes the sound of ends in an Output tile,
which sets how the finished sound sits in the mix.

| Setting | What it does |
| --- | --- |
| Mixer No. | Which of the four [submixers](MIXERS.md) the instrument plays into. |
| Pan | Where the sound is between the speakers. 50% is the center. |
| Volume | How loud the whole instrument is, after its effects, from 0% to 150%. |

## FluidSynth Instruments

When a part calls for a real instrument, such as a piano, an upright bass or a
brass section, the engine Sampled (FluidSynth) plays it with one of General
MIDI's 128 sounds. The quality depends on the SoundFont that is installed
([FluidSynth](FLUIDSYNTH.md)), and because the sound passes through the same
four [effect](synths/EFFECTS.md) slots and Output as a built-in synth, a plain
sampled piano can be given tape, chorus or reverb like anything else.

![The FLUIDSYNTH tile of a FluidSynth instrument](screenshots/fluidsynth_sound.png)

**GM sound** chooses the sound, and `L` in its list plays the one under the
cursor, which makes it quick to compare a few. A drum track plays the General
MIDI drum kit.

> [!NOTE]
> FluidSynth plays at most 15 melodic tracks at a time. Muted tracks and drum
> tracks do not count.

An open hi-hat is cut off by the closed one only when the same instrument
plays both. Where they are on two tracks, set the Engine of one track to Use
from other track so that they share an instrument.

## Plugin Instruments

A track can play a VST3 synth that is installed on the computer in
place of a built-in synth. Familiar sounds stay in use, while the part is
still written in llamatron's patterns, and the plugin's sound still goes
through llamatron's effects and mixers and into its WAV export.

![The Plugin tile of a plugin instrument](screenshots/plugin_tile.png)

**Plugin** lists every plugin in `/Library/Audio/Plug-Ins/VST3` and
`~/Library/Audio/Plug-Ins/VST3`, and **Open** shows the plugin's own window,
where its sound is chosen and shaped. Whatever is set there is saved with the
set, so the song sounds the same when it is opened again. A few things are
worth knowing before relying on a plugin:

- Undo does not take back a change made in the plugin's window.
- A set that names a plugin this computer does not have shows it as
  `(not installed)`, and its track is silent until the plugin is installed.
- A plugin built only for Intel Macs needs Rosetta on a Mac with Apple
  Silicon.

An effect slot of any instrument can also hold a VST3 effect, as
[Plugin (VST3)](synths/EFFECTS.md#plugin-vst3) describes.

## MIDI

With Engine set to MIDI, a track plays something outside llamatron, and the
most rewarding use of that is a hardware synth. The track sends the synth its
notes, and if the synth's audio output is plugged into an audio interface,
its sound comes back into llamatron, where it goes through the track's effects
and its mixer and ends up in the WAV export beside the built-in synths.
[Hardware Synths](HARDWARE_SYNTHS.md) walks through the setup, which is done
once for each synth: it is saved as a named device that every set can use.

The same engine can send a track's notes to a digital audio workstation (DAW)
or another program on the same Mac, which [MIDI Output](MIDI_OUTPUT.md)
covers.

| Setting | What it does |
| --- | --- |
| Device | The synth or program to play. The fields under it, from Name to Gain, are the device's own. |
| Keyswitch lead | How many milliseconds before its note a keyswitch is sent, from 0 to 500 |
| Glide | Plays the pattern's glide steps, by running each glided note on into the next so that a synthesizer with portamento slides |

Only one track plays a device directly. When a second track should play the
same synth, give it [Use from other track](#use-from-other-track).

## Use From Other Track

Sometimes two tracks should be one instrument: a bass line
and its fills on separate tracks so that they can be arranged separately, yet
played by the same monosynth, or an open and a closed hi-hat on two tracks
that still cut each other off as they do on a real drum machine. Setting a
track's Engine to Use from other track, and choosing the other track in the
Track field, does this: the track has no sound of its own and plays its notes
on the other track's instrument.

Each track still has its own Mute, Solo and Velocity. On a synth that plays
one note at a time, a new note from either track cuts off the other's, exactly
as it would if both parts were on one track.

## Listening

`L` plays the instrument over and over until it is pressed again. What it plays
depends on how the page was reached, so that the sound is heard in the music
that was being worked on:

| How the page was reached | What plays |
| --- | --- |
| From a clip | The clip |
| From a pattern | The pattern |
| From the track's header | A short built-in phrase: a scale for a melodic sound, chords for a synth made for chords, a beat for drums |

On a drum kit, with one drum chosen, `L` plays that drum alone.

### Preview Words

A [Speech](synths/oscillators/SPEECH.md) instrument says its preview words
when it is listened to or played from a MIDI keyboard. `P`, or the button Preview
words, changes them.

## Keyswitches

Many sample libraries can play one instrument in several ways, such as a
violin bowed, plucked or tremolo, and they change from one to another when
they receive a keyswitch: a note, usually far below the instrument's range,
that makes no sound itself. With keyswitches a single violin track can play a
sustained line and then four pizzicato notes, without a second track.

Every library uses different notes for this, so llamatron gives them names.
The Keyswitch Map of a track gives up to ten keyswitches a name and a note,
and each note of a pattern then chooses its keyswitches by name
([Keyswitches](PATTERNS.md#keyswitches)). A pattern written for one library
therefore still works when the track changes to another: only the map needs
new notes.

### Keyswitch Map

Press `K` on a track's page to open the map, and give each slot that is needed
a name and a note, such as `C0 (24)`. A slot with no note sends nothing.

### How Keyswitches Play

A keyswitch is held for as long as its note. It starts with the note, or
earlier by the track's Keyswitch lead where a library needs a moment to change
over. Scales and generators leave keyswitches alone, so a transposed part
still sends the right ones.

Keyswitches are sent to MIDI devices and VST3 plugins, and are in the MIDI
exports of those tracks. FluidSynth has no use for them, so they are not sent
to it and are not in General MIDI exports.

On a built-in synth that has techniques of its own, such as the
[Guitar](synths/oscillators/GUITAR.md#techniques)'s palm mute, the map starts
filled in with them, and a note's keyswitches choose the technique.

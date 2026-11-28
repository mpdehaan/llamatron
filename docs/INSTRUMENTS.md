# Instruments

An instrument is where a track's notes go when the song plays in real time: a
MIDI device and channel, FluidSynth, or a built-in instrument, a sound
llamatron makes itself. This page covers the Instruments page and the
instrument editor.

![The Instruments page](screenshots/instruments.svg)

## What an Instrument Is

An instrument names what plays it on its Engine tab: LlamaSynth, one of
llamatron's built-in synths; Sampled (FluidSynth), the free software
synthesizer the tracker starts itself; or MIDI, one of the computer's MIDI
output ports, with a channel from 1 to 16. Each track chooses an instrument in
its track editor, and a track with none is left out of real-time playback.
Instruments may share a device and channel, so one synthesizer can play every
track, or each track can have a voice of its own.

An instrument can also choose a General MIDI sound, which FluidSynth plays and
the MIDI (General MIDI) export gives its tracks. An instrument with a sound
but no device serves that export alone, and its tracks are silent in real
time. When no track plays through an instrument that can sound, playback
doesn't start, and a dialog says why. No other export reads an instrument,
since a Live set has instruments of its own.

## FluidSynth Instruments

An instrument whose Engine is Sampled (FluidSynth) plays through
[FluidSynth](FLUIDSYNTH.md). Its Channel shows `(auto)`: each track through
FluidSynth gets its own channel, as the MIDI (General MIDI) export assigns
them, channel 10 for a drum track, where FluidSynth plays drums, and channels
1 to 16 in turn for the rest. Each clip starts by choosing the track's
General MIDI sound.

Under its GM sound, a FluidSynth instrument's Engine tab has a Pan: where the
instrument stands between the speakers, from 0%, hard left, to 100%, hard
right, 50%, the middle, unless set. A guitar a little left and a keyboard a
little right sound like players standing apart on a stage. Once set, each clip
sends it as CC 10 after the General MIDI sound, and the MIDI (General MIDI)
and WAV (FluidSynth) exports place the track there too.

Every example plays as it is: every track plays through a FluidSynth
instrument, with a drum kit for the drum tracks, except in the synth demos,
which play on the built-in synths, so `Space` on Arrange's corner plays any
example. A new set starts with an instrument for each of its tracks.

## Built-in Instruments

A built-in instrument, whose Engine is LlamaSynth, plays a sound llamatron
makes itself, with no device. The sound is made on threads of its own, beside
the one that sends MIDI, and MIDI and FluidSynth are held back by the few
milliseconds the sound takes to reach the speakers, so every instrument lands
together. [Synths](SYNTHS.md) describes the engines, each of their parts, the
Envelopes, Filter, Modulators, Mod Matrix and FX tabs, and how the sound is
made.

## Missing Devices

When a set opens whose tracks play through an instrument that can't sound on
this computer, a dialog says which: FluidSynth when it isn't installed, and
each instrument whose MIDI port isn't connected, such as a set saved on
another computer with `IAC Driver Bus 1`. The set keeps every device, so it
plays again wherever the device is, and the Instruments page can choose
another.

## Instruments Page

`I` on the main screen opens the Instruments page. The list shows each
instrument's device and channel, or its built-in engine, and how many tracks
play through it. A song plays in real time once any of its tracks plays
through an instrument that can sound: a built-in synth, FluidSynth or a MIDI
port.

| Key | What it does |
| --- | --- |
| `A` | Adds an instrument with no device yet, named `instrument-1` and so on, and opens it. |
| `ENTER` | Opens the instrument. |
| `C` | Copies the instrument to the end of the list. |
| `N` | Renames the instrument, updating every track that chose it. |
| `M` | Picks the instrument up: `↑↓` carry it, and `ENTER` drops it. |
| `S` | Sorts the instruments by name. |
| `Bksp` | Deletes the instrument, once no track uses it. |

## Instrument Editor

![An instrument's settings, playing through
FluidSynth](screenshots/instrument_editor.svg)

The editor shows the instrument's Name and how its steps' velocities play,
then its tabs. The first, Engine, chooses what plays the instrument and holds
that engine's settings; a LlamaSynth instrument has seven more, Oscillators,
Envelopes, Modulators, Filter, Amp, FX and Mod Matrix, and every other engine
has the Engine tab alone. A new instrument is off. `Tab` goes to the row of
tabs and back, and Left and Right choose a tab.

| Setting | What it does |
| --- | --- |
| Name | `ENTER` renames the instrument. |
| Default velocity | The velocity a step with none typed plays at on the instrument's tracks, 1 to 127, 127 unless set. A track's own Default velocity wins. An instrument that sounds harsh at full velocity is set once here. |
| Accent | What a step with its Accent on adds to its velocity on the instrument's tracks, 0 to 127, `+0` unless set. Each track's own Accent is added to it. See [Tracks](TRACKS.md). |
| Velocity | How loud every clip of the instrument's tracks plays, 0% to 200%, 100% unless set, stacking with each track's, scene's and clip's. An instrument too loud beside the others is set once here. |
| Engine | Off, MIDI, Sampled (FluidSynth) or LlamaSynth: MIDI plays through a device's port, Sampled (FluidSynth) through [FluidSynth](FLUIDSYNTH.md)'s General MIDI samples, LlamaSynth through the built-in synths; Off plays nothing. Choosing another keeps what the others' fields hold. |
| Percussion | A toggle, `○` off unless set: a percussion instrument plays on drum tracks, through MechaDrum or FluidSynth's drum kit. It changes only while no track plays the instrument, which the status line names otherwise, and asks first, starting on NO, since the built-in synth settings give way to the new role's first engine. |
| Device (MIDI) | The MIDI output port, chosen with `ENTER` from `(none)`, then the computer's current ports, sorted. A port the set names that has disconnected is still offered, so the set opens without it and keeps it. `Bksp` sets none. |
| Channel | 1 to 16, as the device numbers them. `[` and `]` step it, and `ENTER` types it. On FluidSynth it shows `(auto)`, since each track gets its own channel, or `10 (drums)` on a percussion instrument, and can't be changed. |
| GM sound (FluidSynth) | One of General MIDI's 128 sounds, or `(none)`. `ENTER` opens a picker of General MIDI's sixteen families with `(none)` above them: `Space` or `ENTER` on a family opens its eight sounds, `/` searches every sound, and `L` (listen) plays the sound under the cursor as a scale through FluidSynth, or, where FluidSynth is not installed, through the song's Preview instrument in that device's own sound. `[` and `]` step through the sounds by number, and `Bksp` sets none. A drum track always plays channel 10's drum kit. |
| Pan (FluidSynth) | A FluidSynth instrument's place between the speakers, 0% hard left to 100% hard right, `50% (center)` unless set. `[` and `]` step it, `ENTER` types it, and `Bksp` brings back the middle. |
| Keyswitch lead (MIDI) | How many milliseconds before its note a keyswitch is sent, 0 to 500, `0 ms` unless set. `[` and `]` step it, and `ENTER` types it. See Keyswitches below. |
| Latency (MIDI) | How many milliseconds earlier the instrument's notes are sent, 0 to 500, `0 ms` unless set, for a device slow to sound. |
| Oscillators, Envelopes, Filter | Each part's Type and its settings, and the Voice. See Built-in Instruments above. |
| Amp | The Amp each note ends in, and its settings. See [Amp](synths/AMP.md). |
| Modulators: Mod 1 to 4 | Whether each is on, its Shape, Sync, Speed, Rate, Fade in and Restart. See Built-in Instruments above. |
| FX: FX 1 and 2 | Each effect and its settings. See Built-in Instruments above. |
| Matrix: Slot 1 to 6 | Each slot's Source, Via, what it Moves and its Amount. See Built-in Instruments above. |
| Preview pattern | A button that opens the instrument's own preview pattern in the pattern editor, for designing a sound before there is any music. Each instrument has its own, kept inside it in the set file and renamed, copied and deleted with it; no list of patterns shows it. It starts as sixteen sixteenth notes running up and down C major from middle C, on a hidden chromatic scale so any note can be written without choosing a key, or, for a built-in drum, a C on each quarter in the set's drum octave. |
| Listen | A button: `ENTER` on it, or `L` from any field, plays the preview pattern over and over until `L` again, as does `L` in the preview pattern itself. Edits to the instrument and the pattern are heard as it plays, and leaving the page stops it. An instrument whose Engine is Off is refused. |
| Keyswitch Map | A button: `ENTER` on it, or `K` from any field, opens the instrument's Keyswitch Map. See Keyswitches below. |

## Keyswitches

A keyswitch is a note a plugin reads as an order to change how it plays, such
as a string library's sustain, staccato and pizzicato, rather than a note to
sound. An instrument holds a Keyswitch Map of ten slots, numbered 0 to 9, each
with a name and the note that switches it. A pattern's steps name slots, on
the Keyswitch row ([Patterns](PATTERNS.md)), so one pattern works with
whatever notes the instrument's plugin uses.

### Keyswitch Map

| Key | What it does |
| --- | --- |
| Up, Down | Move through the ten slots, and down from the last slot to the OK and CANCEL buttons. |
| Left, Right | Right moves from the slot's name to its note, under the NOTE heading, and Left moves back; the triangle stands before the one the cursor is on. Up and Down keep that place, so one slot after another can be named. |
| `N` or `F2` | Names the slot, from the name or the note. A blank name leaves the slot without one. |
| `ENTER` | On a slot's name, names the slot. On a slot's note, opens the note picker. On a button, presses it. |
| `Bksp` | Empties the slot, its name and its note. |
| `O` | OK: the ten slots go into the instrument together, as one undo step. |
| `ESC` | CANCEL: nothing changes. |

A note is written in the set's octave labels with its MIDI number, such as
`C0 (24)`; a slot with no note shows `(none)` under NOTE. A slot may have a
name and no note yet; a step naming it plays nothing for it until it has one.

### Note Picker

The note picker, drawn over the Keyswitch Map, shows one octave of keys, the
octave picked apart from the key. Left and Right move along the keys, Up and
Down change the octave, `ENTER` takes the note and `ESC` closes the picker
unchanged. It opens on the slot's own note; for a slot with no note, a half
step above the highest note in the map, or on the lowest C when the map is
empty.

### How Keyswitches Play

A step's keyswitch notes start at the same moment as its note and are sent
before it, each lasting as long as the note is written, ties included. For a
plugin that needs the keyswitch earlier, the instrument's Keyswitch lead sends
every keyswitch that many milliseconds before its note. A keyswitch moves with
its note when a groove, a Rush or a Drag moves the note. Nothing else touches
a keyswitch: a track's Transpose, the scale, a strum and every other generator
leave the note exactly as the map holds it, and its velocity is always 100.

Keyswitches go to an instrument that plays through a MIDI port, and into the
MIDI file, MIDI stems, MIDI clips and Ableton Live set exports. An instrument
that plays through FluidSynth sends none, and the General MIDI file and the
WAV file leave them out, since a General MIDI player would sound each
keyswitch as a low note.

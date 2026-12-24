# Importing

Import a MIDI file as a new song. llamatron works out its tracks, patterns and
scenes, and keeps every note it can.

## Starting an Import

Click Import MIDI in the top bar, or choose it from the File menu, and choose
a file ending in `.mid` or `.midi`. Or drop the file on the window. A file that
is not MIDI, or is too damaged to read, is refused, saying why. The import
dialog shows what the file contains above its settings, and what the import will
make below them.

| Key | What it does |
| --- | --- |
| Up, Down | Pick a setting |
| `[`, `]` | Step the setting |
| `Space` | Turns Use unique names or Import CCs on or off |
| `ENTER` | On Song name, types the name in its box. On Longest pattern and Step size, lists the choices, as a click does. |
| `Bksp` | Gives the setting back its default |
| `Ctrl+Z`, `Ctrl+Y` | Put the last setting you changed back, and change it again |

Click Import, and the new song becomes the current song, shown on Arrange.
The message above the page says what the import made, and `Ctrl+Z` undoes it. Cancel,
or `ESC`, adds nothing.

The files in `examples/midi/` are public domain tunes to try.

## Import Settings

| Setting | What it does |
| --- | --- |
| Song name | The name of the new song. By default it is the file's name. |
| Longest pattern | 8, 16, 32, 64 or 128 steps. The default is 32. Longer patterns make fewer patterns and scenes, and shorter ones are easier to edit. |
| Use unique names | Gives every pattern a name of its own. It is on by default. When it is off, an identical pattern already in the set is used again. |
| Chords | "as chords" writes notes that start and end together on the Chord row. "as extra tracks" puts each note on a track of its own. |
| Import CCs | Imports up to four CCs for each track. The mod wheel, volume and sustain pedal come first, then the ones sent most. It is on by default. |
| Step size | How long a step is. "auto" chooses for each pattern. |

The dialog lists anything that has to change, such as notes moved to the
nearest step, CCs left out, or notes too low to write. Pitch bend cannot be
imported. Swing becomes plain notes, and no groove is made.

## What an Import Makes

**Scenes** start where no note is held across, and at each change of key or
tempo. They are named after the bars they play, such as `bars 1-4`. Each
scene's Scale is set to its key.

**Tracks** come from the file's tracks:

- Each drum sound becomes a drum track, such as `kick` or `closed hat`.
- A track that plays both hands is split into treble and bass.
- Overlapping notes in one track are spread over tracks lettered `a`, `b` and
  so on.
- Legato notes stay on one track, and use Glide.

Each track's instrument plays the file's General MIDI sound through
FluidSynth, or a piano if the file does not choose one. Change it on the
track's [Instrument page](INSTRUMENTS.md). FluidSynth plays at
most 15 melodic tracks, so the Engine of any others is set to Off and the
dialog says so.

**Patterns** are named after their track, such as `lead-1`. A phrase that
returns uses the same pattern again, and repeated bars use the clip's Repeat.

**CC values** go on the steps where they are sent. Recorded sweeps use Slide.

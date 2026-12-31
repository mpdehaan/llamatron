# Importing

Importing turns a MIDI file into a llamatron song that can be worked on
further. A MIDI file is one long stream of notes for each instrument, and a
llamatron song is made of short patterns arranged in scenes, so an import does
more than copy notes: it finds the sections of the piece and makes a scene of
each, cuts every part into patterns, and notices where a phrase comes back so
that one pattern can serve each time. The result is a song to
rearrange, give new sounds, and run through generators, whether it began as a
sketch from another program, a part played into a DAW, or a classical
piece to study and change.

## Starting an Import

Click Import MIDI in the top bar, or press `Ctrl+I`, and choose a file ending
in `.mid` or `.midi`. The file can also be dropped on the window.

The import dialog then shows what the file contains and what the import will
make of it, so the settings below can be tried, and the number of tracks,
patterns and scenes seen to change, before anything is added to the set. Click Import,
and the new song becomes the current song, beside the songs the set already
had. If the result disappoints, `Ctrl+Z` takes the whole import back,
ready for other settings.

The files in `examples/midi/` are public domain tunes to try this on.

## Import Settings

| Setting | What it does |
| --- | --- |
| Song name | The name of the new song. |
| Longest pattern | 8, 16, 32, 64 or 128 steps. Longer patterns make fewer patterns and scenes, and shorter ones are easier to edit. |
| Use unique names | Gives every pattern a name of its own. When it is off, an identical pattern that the set already has is used again. |
| Chords | "as chords" writes notes that start and end together as a chord. "as extra tracks" puts each note on a track of its own. |
| Import CCs | Imports up to four CCs for each track: the mod wheel, volume and sustain pedal first, then the ones sent most. |
| Step size | How long a step is. "auto" chooses for each pattern. |

Not everything in a MIDI file has a place in a pattern, and the dialog lists
what has to change, such as notes moved to the nearest step or CCs left out.
Pitch bend cannot be imported, and a swung file becomes plain notes, with no
groove made from its swing.

## What an Import Makes

**Scenes** are the sections that the import finds. A new scene starts at a point
that no note is held across, and at each change of key or tempo. Each
is named after the bars it plays, such as `bars 1-4`, and has the Scale of its
key, so that the patterns in it are written in that key.

**Tracks** come from the file's tracks, with a few changes that make them
easier to work with:

- Each drum sound becomes a drum track, such as `kick` or `closed hat`.
- A track that plays both hands is split into treble and bass.
- Notes that overlap in one track are spread over tracks lettered `a`, `b` and
  so on.
- Legato notes stay on one track, and use Glide.

So that the song sounds like the file at once, each track plays the
file's General MIDI sound through FluidSynth, or a piano if the file does not
choose one. From there any track can be given a built-in synth on its
[page](INSTRUMENTS.md).

> [!NOTE]
> FluidSynth plays at most 15 melodic tracks. The Engine of any others is set
> to Off, and the dialog says so.

**Patterns** are named after their track, such as `lead-1`. A phrase that
returns uses the same pattern again, and repeated bars use the clip's Repeat.

**CC values** go on the steps where they are sent. Recorded sweeps use Slide.

# About Demos

The example sets are in `examples/`: `learning/`, demos that each teach one
feature a scene at a time, most on a well-known tune, numbered in learning
order; `synth/`, songs played wholly on the built-in synths; `mashups/`, a
well-known tune set on a band of another genre, in a folder for each genre;
`by_genre/`, every other song, in a folder for each genre; and `midi/`, MIDI
files to try the import on. The table below lists the demo pages.

The demos are starting points; many improve with editing, exported to Ableton
Live, or sent in real time to synths being tweaked as they play.

## Opening a Demo

Start llamatron from the project folder and press `Ctrl+O`, or `O` on the main
screen. The Open page starts in `examples/`: `ENTER` goes into a folder, such
as `learning/`, and `ENTER` on a file opens the demo. A demo can also be named
when llamatron starts:

```
./llamatron.sh examples/learning/11_sailor_arpeggiator.yml
```

To play a set, open it, press `A` for Arrange, go to the top left corner and
press Space. The synth demos play on llamatron's built-in synths with nothing
installed; every other set plays through FluidSynth, each track on a General
MIDI sound chosen for it, once FluidSynth is installed with
`sh user_scripts/install_fluidsynth.sh`.

FluidSynth has one basic sound for each of General MIDI's 128 instruments, so
the demos sound better on the built-in synths or other instruments. Many songs
were made quickly while the project was young and are improved over time, so a
demo's video may show an older version of the song or of llamatron.

A demo can also be exported straight to a Live set, then opened in Live with
an instrument put on each track:

```
./llamatron.sh examples/learning/11_sailor_arpeggiator.yml --to ableton --replace
```

Live's scenes keep the demo's scene names, which say what each one shows, and
each clip is named after the pattern it plays. Launch the scenes from the top,
one at a time. Every demo also has notes, at the top of the file, which
explain it in more detail and say what to keep in mind when changing it; the
Notes field of the File/Global page opens them.

Every example set is protected: `Ctrl+S` offers to save a copy under another
name. The File/Global page's Protected setting turns the protection off,
though copying a demo first is better.

## Demo Pages

Each page describes its demos: what each plays, how long, the features it uses
and its video where there is one, with a link to the demo's file.

| page | demos |
| --- | ---: |
| [Tutorial Demos](demos/TUTORIAL.md) | 26 |
| [Blues](demos/BLUES.md) | 3 |
| [Blues Mashup](demos/BLUES_MASHUP.md) | 1 |
| [Children's](demos/CHILDRENS.md) | 1 |
| [Classical](demos/CLASSICAL.md) | 3 |
| [Country](demos/COUNTRY.md) | 1 |
| [Electronic](demos/ELECTRONIC.md) | 15 |
| [Electronic Mashup](demos/ELECTRONIC_MASHUP.md) | 7 |
| [Exercise](demos/EXERCISE.md) | 6 |
| [Folk](demos/FOLK.md) | 3 |
| [Funk Mashup](demos/FUNK_MASHUP.md) | 1 |
| [Gospel](demos/GOSPEL.md) | 1 |
| [Jazz Mashup](demos/JAZZ_MASHUP.md) | 2 |
| [Metal](demos/METAL.md) | 2 |
| [Metal Mashup](demos/METAL_MASHUP.md) | 3 |
| [Pop](demos/POP.md) | 7 |
| [Ragtime](demos/RAGTIME.md) | 1 |
| [Rock](demos/ROCK.md) | 11 |
| [Rock Mashup](demos/ROCK_MASHUP.md) | 6 |
| [Soundtrack](demos/SOUNDTRACK.md) | 7 |
| [Synth](demos/SYNTH.md) | 5 |
| [TV Theme](demos/TV_THEME.md) | 13 |
| [Video Game](demos/VIDEO_GAME.md) | 4 |
| [World Mashup](demos/WORLD_MASHUP.md) | 1 |

## Additional Preview Options

`sh user_scripts/demos_to_midi.sh` exports every demo as a General MIDI file
in `output/previews/`, which any MIDI player plays;
`sh user_scripts/demos_to_wavs.sh` turns every demo into a WAV file there,
through FluidSynth ([User Scripts](USER_SCRIPTS.md#listening-to-the-demos)).

## Silent Tracks

A track whose name has SILENT in it is muted: its settings have `mute: true`,
so Live starts with it switched off. Its clips are still written, so the track
can be switched on to hear them, and other tracks can grab notes from it,
which is what silent tracks are for.

## MIDI Files for Import

Public domain tunes as MIDI files, for trying the tracker's MIDI import on:

- `entertainer.mid`: The Entertainer, from the Mutopia Project, with its
  LilyPond source `entertainer.ly`. The Entertainer demo was cut from it.
- `wellerman.mid`: The Wellerman, the arrangement demo's song, exported with
  MIDI (Multitrack).
- `pachelbel_canon.mid`: Pachelbel's Canon, the classical demo's song,
  exported the same way.

## Tune Sources

Every tune is in the public domain. The notes and tempos come from these
transcriptions, and each demo's notes say which one it used:

- Drunken Sailor, Simple Gifts, Ode to Joy, In the Hall of the Mountain King
  and Pachelbel's Canon: the transcriptions at
  [flutetunes.com](https://www.flutetunes.com), using their tempos.
- The Wellerman: the sung setting, with lyrics and chords, at
  [The Session](https://thesession.org/tunes/20383) (setting 8). No original
  tempo is known, so 100 BPM is an estimate.
- Für Elise: written from the well-known opening.
- The groove demo's shuffle is llamatron's own tune, written for the demo.
- The Entertainer: the [Mutopia Project](https://www.mutopiaproject.org)'s
  typesetting of the 1902 edition, which its typesetter placed in the public
  domain, at its tempo of 72.

`tests/data/demo_sources/make_demos.py` wrote the first version of every demo
but the ties and groove demos, which were written by hand, from notes written
into it and, for The Entertainer, from `examples/midi/entertainer.mid`, kept
with its LilyPond source among the MIDI files to import. Running it overwrites
every demo, changes by hand included, so it is only for starting over.

The tests load, export and save every demo on each run, without checking what
they play, so editing a demo is safe as long as it still loads. The tests also
run the generator into a temporary folder and check what it writes against its
sources: that The Entertainer it makes plays the notes of `entertainer.mid`,
and that the hocketing voices it makes add up to the melody.

# Concepts

The other pages each cover one part of the tracker in full. This page covers
the ideas that join them, in the order a song grows: hearing it while
working, moving one figure through chords, shaping sections, adding
randomness, passing a melody between voices, performing, and recording and
exporting. Each section gives the idea, then the pages and keys, with links to
the details. It follows on from the first song of
[Getting Started](GETTING_STARTED.md): a melody, a kick drum and a scene that
plays them.

## Enabling Audio

A song is easiest to write when every change is heard as it is made. llamatron
plays a set in real time through its instruments, each with an Engine:
LlamaSynth, one of the built-in synths; Sampled (FluidSynth), the software
synthesizer the tracker starts itself; or MIDI, a port connected to a
synthesizer or DAW. Each track plays through an instrument of its own, made
with the track. While a song plays, every edit on any page is heard, at the
moment the song's Live response setting says.

1. On the main screen, press `I` for Instruments and `ENTER` on a track's
   instrument. On its Engine tab, choose the Engine: LlamaSynth, Sampled
   (FluidSynth) with a GM sound, or MIDI with a Device and Channel. See
   [Instruments](INSTRUMENTS.md) and [Synths](SYNTHS.md).
2. To play a track through another instrument, press `ENTER` on the track's
   name on Arrange and choose it on the track editor's Instrument field. See
   [Tracks](TRACKS.md).
3. On Arrange, press `Space` on the top left corner, where `▶ song` shows. The
   song plays on through every page. See [Playing Live](PLAYING_LIVE.md).

## Chord Progressions

A pattern is written once and played in many places, and a generator changes
how it plays without changing what it says. The most useful case is a chord
progression: a one-bar figure over chord I, an arpeggio, a bass line or a
chord, moved through the chords by a Chords generator in Progression mode, so
one bar becomes a whole section, and changing the progression rewrites the
section without touching the pattern.

1. On Patterns, `P`, write a one-bar figure on degree 1. See
   [Patterns](PATTERNS.md).
2. On Generators, `G`, press `A` and choose Chords. On its page, set Mode to
   Progression, press `ENTER` on Chords, then `H` to pick a named progression,
   such as pop or twelve-bar blues, matched to the song's scale. See
   [Chords](generators/CHORDS.md).
3. On Generators, add a chain and put the Chords generator in it. See
   [Chain](generators/CHAIN.md).
4. Put the chain on the clips that play the figure, on the clip page's
   Generators field, or on the Scene page to move a whole section, or in the
   track editor to move every clip of a track. See [Clips](CLIPS.md) and
   [Scenes](SCENES.md).
5. For chords that move smoothly rather than jump, switch on the Chords
   generator's Voice leading. See
   [Chords](generators/CHORDS.md#voice-leading).

`examples/learning/06_chord_progression_generator.yml` is this recipe,
finished.

## Shaping Sections

A section often changes over its length: a build grows denser, a crescendo
louder, a breakdown thinner. Three settings do this, each a percentage that
ramps from a start to an end: Density, how many notes play; velocity, how
loud; and Articulate, how long they sound.

1. On Arrange, copy a scene with `C` for the next section, and change its
   clips. See [Arrange](ARRANGE.md).
2. On the Scene page's Shapes tab, set Density's Start to 25 and End to 100:
   the section starts sparse and fills in. `+ Velocity Ramp In` and
   `+ Velocity Ramp Out` fade the section in and out, and `+ Articulate` does
   for length what Density does. See [Scenes](SCENES.md).
3. To give many sections one shape, changed in one place, put a Shapes
   generator in a chain on those scenes instead. See
   [Shapes](generators/SHAPES.md).

`examples/by_genre/electronic/edm_density.yml` and
`examples/learning/14_bolero_swell.yml` show both ways.

## Introducing Randomness

A part that plays the same every time can sound mechanical. llamatron varies a
song by chance, under control: every play and every export draws the random
choices afresh, so each is a new take.

1. On a pattern's rows, set Probability on a few steps, so their notes come
   and go. See [Patterns](PATTERNS.md).
2. Through the pattern editor's `R` (Reconfigure), choose a play direction,
   such as pendulum or brownian.
3. On the Song page, choose a groove for swing. See [Grooves](GROOVES.md).
4. For a part that wanders slowly over the whole song, add a Drift generator
   to the clips' chains. See [Drift](generators/DRIFT.md).

## Hocketing

A hocket passes a melody between voices, one note each, as singers did in
early music. One track plays the melody as a source, and a Hocket generator
deals its notes out among other tracks, so no single sound plays every note.

1. Make a track that plays the melody, and turn its Mute on in the track
   editor, so it is only a source.
2. Make three or four tracks, each with an instrument and a pattern of rests.
3. On Generators, add a Hocket, and choose the melody's track on its Source
   Track field.
4. Put the Hocket's chain on the voices' clips. The voices take turns at the
   melody, a note each.

See [Hocket](generators/HOCKET.md). `examples/learning/17_hocket_shanty.yml`
does this with four voices.

## Performing

A song can be performed rather than played from the top: scenes and clips are
launched by hand, held, and changed as they play, every launch landing on the
next bar.

1. On the Song page, set Live response to "next bar", so edits land on the
   beat, or "ASAP" for at once. See [Object Model](OBJECT_MODEL.md).
2. Play from Arrange, and launch scenes with `Space` on their names, or a
   single clip with `Space` on it; each launch waits for the next bar. See
   [Playing Live](PLAYING_LIVE.md).
3. To hold a section, turn on its clips' Loop on the clip page, and the scene
   plays on. Then change anything, a scale, a pattern or a generator, and hear
   it come in.
4. On Arrange, `Z` shows a visualizer over the clips while the song plays. See
   [Visualizers](VISUALIZERS.md).

## Recording and Exporting

A finished song leaves the tracker as a video, as audio, or as a project to
finish in a DAW.

- **A video:** `sh user_scripts/record.sh --sound fluidsynth --interactive
  examples/learning/01_hello_world.yml` records a performance of a set,
  ending when it is stopped on the corner; the other recording scripts play a
  set by itself or through a DAW. See [Recording](RECORDING.md).
- **Audio:** `Ctrl+X` and WAV (FluidSynth) writes the song as a WAV file. See
  [Exporting](EXPORTING.md).
- **A DAW project:** `Ctrl+X` and Ableton Live set, or one of the MIDI kinds
  for another DAW, then add instruments, effects and mixing there. See
  [Exporting](EXPORTING.md).

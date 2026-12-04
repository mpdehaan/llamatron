# Concepts

This page shows how to do the common things that use several pages at once.
It follows the first song of [Getting Started](GETTING_STARTED.md).

## Enabling Audio

The instrument settings on a track control what sounds are played when notes
are received.

1. On Arrange, press `ENTER` on the track's name, then `I` for its instrument
   settings.
2. On the Settings tab, choose the Engine. Synth plays a built-in synth, Sampled
   (FluidSynth) plays General MIDI sounds, and MIDI plays a connected device or
   DAW. See [Instruments](INSTRUMENTS.md) and [Synths](SYNTHS.md).
3. On Arrange, move to the top left corner, where `▶ song` shows, and press
   `Space`. See [Playing Live](PLAYING_LIVE.md).

The song keeps playing on every page, and edits are heard as it plays.

## Chord Progressions

Write one bar over chord I, and a Chords generator moves it through a whole
progression. Changing the progression does not change the pattern.

1. Press `P` for Patterns, and write a one-bar figure on degree 1. See
   [Patterns](PATTERNS.md).
2. Press `G` for Generators, then `A`, and choose Chords. Set Mode to
   Progression. Press `ENTER` on Chords, then `H` to pick a progression, such
   as pop or twelve-bar blues. See [Chords](generators/CHORDS.md).
3. Add a chain on the Generators page, and put the Chords generator in it. See
   [Chain](generators/CHAIN.md).
4. Add the chain to the clips that play the figure, on the clip page's
   Generators field. To change a whole section, add it on the Scene page. To
   change every clip of a track, add it in the track editor. See
   [Clips](CLIPS.md) and [Scenes](SCENES.md).
5. Turn on the Chords generator's Voice leading for chords that move smoothly
   from one to the next. See [Chords](generators/CHORDS.md#voice-leading).

Open `examples/learning/06_chord_progression_generator.yml` to hear it.

## Shaping Sections

Three settings can rise or fall over a section. Density controls how many
notes play, velocity controls how loud they are, and Articulate controls how
long they sound.

1. On Arrange, press `C` on a scene to copy it, and change the copy's clips.
   See [Arrange](ARRANGE.md).
2. On the Scene page's Shapes tab, set Density's Start to 25 and End to 100.
   The section starts sparse and fills in. The same tab has Velocity Ramp In,
   Velocity Ramp Out and Articulate. See [Scenes](SCENES.md).
3. To use one shape on many sections, put a Shapes generator in a chain, and
   add the chain to those scenes. See [Shapes](generators/SHAPES.md).

Open `examples/by_genre/electronic/edm_density.yml` and
`examples/learning/14_bolero_swell.yml` to hear both ways.

## Introducing Randomness

Random choices are made again each time a song plays or exports, so every take
is different.

1. Set Probability on a few of a pattern's steps, so those notes play only
   some of the time. See [Patterns](PATTERNS.md).
2. In the pattern editor, press `R` (Reconfigure) and choose a direction, such
   as pendulum or brownian.
3. On the Song page, choose a groove for swing. See [Grooves](GROOVES.md).
4. Add a Drift generator to a clip's chain for a part that changes slowly over
   the whole song. See [Drift](generators/DRIFT.md).

## Hocketing

A hocket splits one melody between several tracks, one note each.

1. Make a track that plays the melody. Turn on its Mute in the track editor,
   so that only the other tracks are heard.
2. Make three or four more tracks, and give each a pattern of rests.
3. On Generators, add a Hocket. Choose the melody's track on its Source Track
   field.
4. Add the Hocket's chain to the clips on the other tracks.

See [Hocket](generators/HOCKET.md), and open
`examples/learning/17_hocket_shanty.yml` to hear four voices.

## Performing

Scenes and clips can be launched by hand while the song plays. Each launch
starts on the next bar.

1. On the Song page, choose when edits are heard with Live response. "next
   bar" puts them on the beat, and "ASAP" makes them at once. See
   [Object Model](OBJECT_MODEL.md).
2. On Arrange, press `Space` on a scene's name to launch it, or on a clip to
   launch that clip. See [Playing Live](PLAYING_LIVE.md).
3. To hold a section, turn on Loop for its clips on the clip page.
4. Press `Z` on Arrange to show a visualizer over the clips. See
   [Visualizers](VISUALIZERS.md).

## Recording and Exporting

| To make | Do this |
| --- | --- |
| A video | Run `sh user_scripts/record.sh --sound own --interactive examples/learning/01_hello_world.yml` and perform the set. See [Recording](RECORDING.md). |
| Audio | Press `Ctrl+X` and choose WAV. See [Exporting](EXPORTING.md). |
| A DAW project | Press `Ctrl+X` and choose Ableton Live set, or a MIDI kind for another DAW. Add instruments, effects and mixing there. See [Exporting](EXPORTING.md). |

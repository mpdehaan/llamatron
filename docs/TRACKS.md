# Tracks

A track plays one part of a song, such as a bass or a kick drum, through its
own instrument. Use the track page for settings that apply to every clip on
the track.

![A track's settings](screenshots/track_editor.svg)

## Track Page

On Arrange, press `ENTER` on a track's name. The page has two sides:

| Side | What it is for |
| --- | --- |
| Track | Routing, notes, MIDI CCs and generators, described on this page |
| Instrument | The sound the track plays ([Instruments](INSTRUMENTS.md)) |

Press `I` to change sides. `ESC` moves up to the two sides, where the left
and right arrows also change sides. `ESC` again goes back to Arrange. Arrange
opens the side that was used last.

The Track side is divided into tabs. See
[Settings Pages](GETTING_STARTED.md#settings-pages) for the keys.

| Tab | What it holds |
| --- | --- |
| Track Settings | Name, Routing and Notes |
| MIDI CCs | The CC numbers the track sends |
| Chords, Arp, Accompaniment, Musician, Timing, Phrasing | Generators built into the track. A drum track has no Chords, Accompaniment or Phrasing tab, and a kit no Arp. |
| More Generators | Other generators and chains, which run last |

A generator built into the track plays on every clip that does not use its own
of the same kind. The tab lists the clips that do.

## Settings

| Setting | What it does |
| --- | --- |
| Name | Renames the track everywhere, with `ENTER`. A pattern group of the same name is also renamed, unless the new name is taken. |
| Kind | Shows whether the track is `Normal`, `Drum (Single Voice)` or `Kit`. The kind is chosen when the track is made, and cannot be changed. |
| Mute | Silences the track in playback and in the MIDI and WAV exports. It is switched off in a Live set. Other tracks can still grab its notes. |
| Groove | Plays the track's clips with a groove, in place of the scene's or the song's. `off` plays them straight. `Bksp` goes back to the scene's or the song's. See [Grooves](GROOVES.md). |
| Transpose | Moves every note along the scale, from -24 to 24. In a seven-note scale, 7 is an octave. It has no effect on drum patterns. |
| Lowest octave, Highest octave | The octaves the instrument can play. The piano roll marks notes outside them, when only this track plays the pattern. By default the range is all of MIDI. |
| Default velocity | The velocity of a step that has none of its own, from 1 to 127. By default it comes from the instrument, shown as `80 (from instrument)`. |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. The default is `+15`. The instrument's Accent is added to it. |
| Velocity | How loud the track plays, from 0% to 200%. The default is 100%. It combines with the velocity of the instrument, the scene and the clip. See [Velocity and Velocity Ramps](SCENES.md#velocity-and-velocity-ramps). |

## MIDI CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | The CC number sent by each of a pattern's four CC rows, from 0 to 127. CC 1 is usually the mod wheel, and CC 74 the filter cutoff. By default none is set, and the row sends nothing. `Bksp` clears a number. |

## More Generators

| Setting | What it does |
| --- | --- |
| Generators | Generators and chains that run on every clip of the track, after the clip's own and the scene's. One that is on both the track and the clip runs twice. See [Generators](GENERATORS.md). |

Tracks appear in Live in the same order as on Arrange.

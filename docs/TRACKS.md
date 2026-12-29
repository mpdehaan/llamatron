# Tracks

A track plays one part of a song, such as a bass or a kick drum, through its
own instrument. Use the track page for settings that apply to every clip on
the track.

![A track's Track page](screenshots/track.png)

## Track Page

A track's header on Arrange is two lines tall. The track's name stands on the
upper line. At the header's right, the music symbol stands above the symbol of
the track's kind: a keyboard for a melodic track, a drum for a drum voice, and a
steel drum for a drum kit. The half the cursor is on is lighter, with a heavy
outline. Each half of the header opens one of the track's two pages:

| Half | Page | What it is for |
| --- | --- | --- |
| Upper, with the music symbol | Track | Routing, MIDI CCs and generators, described on this page |
| Lower, with the kind's symbol | Instrument | The sound the track plays ([Instruments](INSTRUMENTS.md)) |

Up and Down move the cursor between the two halves, and Up from a clip lands
on the lower half. Left and Right move from track to track on either half. The
cursor covers the whole width of the half it is on.

Double click the upper half, or press `ENTER` on it, to open the Track page.
The line over the page shows the track, and at its right the instrument, which
opens the Instrument page.
`ESC` goes back to Arrange. Rename, copy, delete and insert act on the whole
track from either half.

The Track page is divided into tabs. Where some do not fit, a black arrow at
the right end of the row shows the next one with each click, and one at the
left end the one before. A small gap sets the tabs apart in five groups: Track
Settings, MIDI CCs, Chords to Accompaniment, Musician to Phrasing, and More
Generators.

| Tab | What it holds |
| --- | --- |
| Track Settings | Name, Routing and Notes |
| MIDI CCs | The CC numbers the track sends |
| Chords, Arp, Accompaniment, Musician, Timing, Phrasing | Generators built into the track, off by default. Turn one on with Enabled, or with a click on the square after the name of its tab: `□` is off, and `▣` is on. A track that plays the built-in [Guitar](synths/oscillators/GUITAR.md#playing-style) has its Accompaniment always on. A drum track has no Chords, Accompaniment or Phrasing tab, and a kit no Arp. |
| More Generators | Other generators, which run last |

A generator built into the track plays on every clip that does not use its own
of the same kind. The tab lists the clips that do.

## Settings

| Setting | What it does |
| --- | --- |
| Name | Renames the track everywhere, with `ENTER`. A pattern group of the same name is also renamed, unless the new name is taken. |
| Kind | Shows whether the track is `Melodic`, `Drum voice` or `Drum kit`. The kind is chosen when the track is made, and cannot be changed. |
| Mute | Silences the track in playback and in the MIDI and WAV exports. It is switched off in a Live set. Other tracks can still grab its notes. |
| Groove | Plays the track's clips with a groove, in place of the scene's or the song's. `off` plays them straight. `Bksp` goes back to the scene's or the song's. See [Grooves](GROOVES.md). |
| Transpose | Moves every note along the scale, from -24 to 24. In a seven-note scale, 7 is an octave. It has no effect on drum patterns. |
| Lowest octave, Highest octave | The octaves the instrument can play. The piano roll marks notes outside them, when only this track plays the pattern. By default the range is all of MIDI. |
| Default velocity | The velocity of a step that has none of its own, from 1 to 127. By default it comes from the song, shown as `100 (from song)`. `Bksp` gives it back to the song. |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. The default is `+15`. |
| Velocity | How loud the track plays, from 0% to 200%. The default is 100%. It combines with the velocity of the scene and the clip. See [Velocity and Velocity Ramps](SCENES.md#velocity-and-velocity-ramps). |

## MIDI CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | The CC number sent by each of a pattern's four CC rows, from 0 to 127. CC 1 is usually the mod wheel, and CC 74 the filter cutoff. By default none is set, and the row sends nothing. `Bksp` clears a number. |

![A track's MIDI CCs tab](screenshots/track_midi_ccs.png)

## More Generators

| Setting | What it does |
| --- | --- |
| Generators | Generators that run on every clip of the track, after the clip's own and the scene's. One that is on both the track and the clip runs twice. See [Generators](GENERATORS.md). |

![A track's More Generators tab](screenshots/track_more_generators.png)

Tracks appear in Live in the same order as on Arrange.

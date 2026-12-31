# Tracks

A track plays one part of a song, such as a bass or a kick drum, through its
own instrument. Use the track page for settings that apply to every clip on
the track.

![A track's Track page](screenshots/track.png)

## Track Page

A track's header on Arrange shows the track's name, and under it the name of its
instrument. At its right is the symbol of the track's kind: a keyboard for a
melodic track, a drum for a drum voice, and a steel drum for a drum kit.

A track has two pages:

| Page | What it is for |
| --- | --- |
| Track | Routing, MIDI CCs and generators, described on this page |
| Instrument | The sound the track plays ([Instruments](INSTRUMENTS.md)) |

Double click the header, or press `ENTER` on it, to open the Track page. The
line over the page shows the track, and at its right the instrument. Click the
instrument there to open the Instrument page. `ESC` goes back to the page shown
before, and `Ctrl+A` to Arrange.

The Track page is divided into tabs. Where some do not fit, a black arrow at
the right end of the row shows the next one with each click, and one at the
left end the one before. A small gap sets the tabs apart in four groups: Track
Settings, MIDI CCs, Chords to Style, and Timing and Phrasing.

| Tab | What it holds |
| --- | --- |
| Track Settings | Name, Routing and Notes |
| MIDI CCs | The CC numbers the track sends |
| Chords, Arp, Style, Timing, Phrasing | Generators built into the track, off by default. Turn one on with Enabled, or with a click on the switch after the name of its tab: right and light is on, and left and black is off. Timing has a switch in the heading of each of its boxes in place of these. A track that plays the built-in [Guitar](synths/oscillators/GUITAR.md#playing-style) has its Style always on. A drum track has no Chords, Style or Phrasing tab, and a kit no Arp. |

A generator built into the track plays on every clip that does not use its own
of the same kind. The tab lists the clips that do. See
[Generators](GENERATORS.md).

## Settings

| Setting | What it does |
| --- | --- |
| Name | Renames the track everywhere, with `ENTER`. A pattern group of the same name is also renamed, unless the new name is taken. |
| Kind | Shows whether the track is `Melodic`, `Drum voice` or `Drum kit`. The kind is chosen when the track is made, and cannot be changed. |
| Mute | Silences the track in playback and in the MIDI and WAV exports. Other tracks can still grab its notes. |
| Groove | Plays the track's clips with a groove, in place of the scene's or the song's. `(no groove)` plays them straight. `Bksp` goes back to the scene's or the song's. See [Grooves](GROOVES.md). |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. The default is `+15`. |
| Velocity | How loud the track plays, from 0% to 200%. The default is 100%. It combines with the velocity of the scene and the clip. See [Velocity](SCENES.md#velocity). |

## MIDI CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | The CC number sent by each of a pattern's four CC rows, from 0 to 127. CC 1 is usually the mod wheel, and CC 74 the filter cutoff. By default none is set, and the row sends nothing. `Bksp` clears a number. |

![A track's MIDI CCs tab](screenshots/track_midi_ccs.png)

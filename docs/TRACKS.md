# Tracks

A track plays one part of a song, such as a bass or a kick drum, through its
own instrument. Its page has the sound it plays, and the settings that apply to
every clip on the track.

## Track Page

A track's header on Arrange shows the track's name, and under it the name of its
instrument. At its right is the symbol of the track's kind: a keyboard for a
melodic track, a drum for a drum voice, and a steel drum for a drum kit. The
kind is chosen when the track is made, and cannot be changed.

Double click the header, or press `ENTER` on it, to open the track's page. It
opens on the sound the track plays, which [Instruments](INSTRUMENTS.md)
describes. `ESC` goes back to the page shown before, and `Ctrl+A` to Arrange.

![The page of a track that plays a built-in synth](screenshots/instrument_settings.png)

The first line of the page has the track's own [settings](#settings). The
buttons under it, at the right, are in two rows. Each opens a window over the
page:

| Button | What its window has |
| --- | --- |
| MIDI CCs | The CC numbers the track sends ([MIDI CCs](#midi-ccs)) |
| Chords, Arp, Style, Timing, Phrasing | Generators built into the track, off by default ([Generators](GENERATORS.md)). A button is lit while its generator is on. Style and Timing have several, and are lit while any of them is on. A drum track has no Chords, Style or Phrasing, and a kit no Arp. |
| Keyswitch map | The names and notes of the instrument's keyswitches ([Keyswitch Map](INSTRUMENTS.md#keyswitch-map)) |

From Preset, press Right to go to the buttons, and `ENTER` or `Space` to open
one. Each change is made at once. `ESC`, the X or a click outside the window
closes it, and that click also does what it does on the page.

A generator built into the track plays on every clip that does not use its own
of the same kind. The window lists the clips that do.

## Settings

These are on the first line of the track's page. Press Up from Engine, Type or
Preset to go to them.

| Setting | What it does |
| --- | --- |
| Mute | Silences the track in playback and in the MIDI and WAV exports. Other tracks can still grab its notes. |
| Name | Renames the track everywhere, with `ENTER`. A pattern group of the same name is also renamed, unless the new name is taken. |
| Groove | Plays the track's clips with a groove, in place of the scene's or the song's. `(no groove)` plays them straight. `Bksp` goes back to the scene's or the song's. See [Grooves](GROOVES.md). |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. The default is `+15`. |
| Velocity | How loud the track plays, from 0% to 200%. The default is 100%. It combines with the velocity of the scene and the clip. See [Velocity](SCENES.md#velocity). |

## MIDI CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | The CC number sent by each of a pattern's four CC rows, from 0 to 127. CC 1 is usually the mod wheel, and CC 74 the filter cutoff. By default none is set, and the row sends nothing. `Bksp` clears a number. |

![The window MIDI CCs of a track](screenshots/track_midi_ccs.png)

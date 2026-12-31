# Tracks

A track is one part of a song, such as the bass, the lead or the kick drum,
together with the one instrument that plays it from the first scene to the
last. On Arrange a track is a column, and the clips in that column are what
the part plays in each section. Whatever is set on the
track applies to all of those clips at once, so the track is the place to
decide things about the part as a whole, such as what it sounds like, how loud
it is against the others, and whether it is always arpeggiated or always
swung.

## Track Page

To open a track's page, double click its header on Arrange, or press `ENTER`
on it.

![The page of a track that plays a built-in synth](screenshots/instrument_settings.png)

Most of the page is taken up by the track's sound, which has a page of this
guide to itself ([Instruments](INSTRUMENTS.md)). The first line has the few
[settings](#settings) of the track itself, and the buttons beside it open the
windows for everything else that belongs to the track:

| Button | What its window has |
| --- | --- |
| Chords, Arp, Style, Timing | The track's [generators](GENERATORS.md), which play on every clip of the track unless a clip has its own of the same kind. A drum track has no Chords or Style, and a drum kit no Arp. |
| MIDI CCs | The CC numbers the track sends. See [MIDI CCs](#midi-ccs). |
| Keyswitch map | The names and notes of the instrument's keyswitches. See [Keyswitch Map](INSTRUMENTS.md#keyswitch-map). |

## Settings

| Setting | What it does |
| --- | --- |
| Mute | Silences the track in playback and in exports. Other tracks can still [grab](CLIPS.md#grabbing-notes) its notes. |
| Name | The track's name |
| Groove | A [groove](GROOVES.md) for this track's clips, in place of the scene's or the song's. `(no groove)` plays them straight. |
| Accent | How much a step's Accent adds to its velocity, from 0 to 127. |
| Velocity | How loud the track plays, from 0% to 200%. See [Velocity](SCENES.md#velocity). |

## MIDI CCs

MIDI CCs are how a pattern turns the knobs of a hardware synth or a plugin,
to open its filter through a phrase, for example. A pattern has four rows for
this ([CCs](PATTERNS.md#ccs)), but it does not say which knobs they are,
because that depends on the instrument. This window does: it gives each of the
four rows a CC number for this track, so the same pattern can drive the cutoff
on one synth and something else on another. CC 1 is usually the mod wheel, and
CC 74 the filter cutoff, but the manual of the synth has the full list. A row
with no number sends nothing.

![The window MIDI CCs of a track](screenshots/track_midi_ccs.png)

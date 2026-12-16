# Musician

A Musician plays a part as a member of a band would. It can play softer under
the tune, wait for gaps, sit out a section or play more gently in a verse. It
uses the notes the pattern wrote, and can move, leave out, repeat or lengthen
them.

## Applying the Generator

Turn on the Musician tab of each track, on the track page. It plays every
clip of the track, after the Accompaniment and before Timing, so it hears and
softens every note an Accompaniment figure strikes. A clip's own Musician tab
replaces the track's for that clip. Set Section on each scene, so that the
Musician knows a verse from a chorus.

Open `examples/learning/24_musician.yml` to hear a band before and after.

## Settings

![The Musician tab of a track](../screenshots/musician.png)

| Setting | Choices | Default |
| --- | --- | --- |
| Instrument | One of fifteen players | "rhythm guitarist" |
| Chords from | A track, or "(none)" | "(none)" |
| Tune from | A track, or "(none)" | "(none)" |
| Activity | "sparse", "light", "as written", "busy", "very busy" | "as written" |
| Loudness | -3 to 3 | 0 |
| Looseness | 0 to 3 | 0 |
| Gives way | "none", "some", "often", "plays in the gaps" | Set by the instrument |
| Accents | "none", "downbeat", "backbeat", "offbeats" | "none" |
| Notes | "as written", "held", "short" | Set by the instrument |
| Range | "low", "as written", "high" | "as written" |
| Plays, in the Sections table | on or off | on |
| Played, in the Sections table | "whole", "softer", "thinned", "head only", "muted", "hits" | "whole" |

A drummer and a percussionist do not have Chords from or Range.

### Instrument

| Players | What they do by default |
| --- | --- |
| "rhythm guitarist", "backing piano", "backing organ", "backing synth", "backup singers", "horn section", "string section" | Play softer under the tune |
| "lead guitarist", "lead organ", "lead piano", "lead synth", "answering player" | Play only where the tune rests |
| "bassist" | Plays throughout |
| "drummer", "percussionist" | Play drums, which do not follow chords |

Organs, synth pads, singers and strings hold each note until the next. A horn
section plays short stabs. Gives way and Notes change these.

### Chords From and Tune From

Chords from chooses a track whose chords the part follows. Write the part over
chord I. It works the same as
[Follow Progression](CHORDS.md#follow-progression), so no Chords generator is
needed.

Tune from chooses the track that plays the tune, so that Gives way can make
room for it.

### Touch

| Setting | What it does |
| --- | --- |
| Activity | How much of the part plays. "light" keeps notes on beats and long notes, and "sparse" keeps beats one and three. "busy" repeats quarter notes and longer, and "very busy" repeats eighths and longer. |
| Loudness | Makes the part louder or softer |
| Looseness | Varies how loud each note is |
| Gives way | What happens under the tune. "some" is softer, "often" is softer still and only on beats, and "plays in the gaps" is silent until the tune rests. |
| Accents | Which beats are louder. "downbeat" is the first note of the bar, "backbeat" is beats two and four, and "offbeats" is between the beats. |
| Notes | Holds each note until the next, or plays it short |
| Range | Moves the part down or up an octave, within what the instrument can play |

### Sections Table

The table under the Musician tab's columns has a row for each kind of section
the song's scenes are, or the Musician names, such as verse or chorus. Plays
is a toggle that `Space` or `ENTER` turns on or off. Played chooses how the
part is heard there, with `[`, `]` or its picker, and shows `·` while Plays is
off. Down from the foot of the columns goes to the table, and Up from its
first row goes back. A song whose scenes name no kind of section has no table.

| Played | What is heard |
| --- | --- |
| "whole" | The whole part |
| "softer" | Every note softer |
| "thinned" | Only notes on a beat |
| "head only" | The first bar of every two |
| "muted" | Very short notes, as a palm mute |
| "hits" | Only the first note of each bar, kept short |

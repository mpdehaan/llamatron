# Musician

A Musician plays a part as a member of a band would. Until you set anything,
it plays the part exactly as it is written. It can play softer under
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
| Chords from | A track, or "(none)" | "(none)" |
| Tune from | A track, or "(none)" | "(none)" |
| Activity | "sparse", "light", "as written", "busy", "very busy" | "as written" |
| Loudness | -3 to 3 | 0 |
| Looseness | 0 to 3 | 0 |
| Gives way | "none", "some", "often", "plays in the gaps" | "none" |
| Accents | "none", "downbeat", "backbeat", "offbeats" | "none" |
| Notes | "as written", "held", "short" | "as written" |
| Range | "low", "as written", "high" | "as written" |
| Plays, in the Sections table | on or off | on |
| Played, in the Sections table | "whole", "softer", "thinned", "head only", "muted", "hits" | "whole" |

On a drum track, a Musician does not have Chords from or Range. Gives way
shows once Tune from names a track, and its open list says beside each choice
how the part plays under the tune.

### Chords From and Tune From

Chords from chooses a track whose chords the part follows, whatever the
track's sound. Write the part as it plays on chord I, and set Chords from:
until you do, the part plays as written. It works the same as
[Follow Progression](CHORDS.md#follow-progression), so no Chords generator is
needed.

Tune from chooses the track that plays the tune, so that Gives way can make
room for it.

### Touch

| Setting | What it does |
| --- | --- |
| Activity | How much of the part plays. "light" plays three quarters of each bar's notes and "sparse" plays half, leaving out the notes between the beats first and never the first note of the bar. "busy" strikes notes of a quarter or longer again on every quarter, and "very busy" strikes eighths and longer again on every eighth. A note exactly that long is struck twice. |
| Loudness | Makes the part louder or softer |
| Looseness | Varies when each note starts, by up to 4 milliseconds a step, and how loud it is |
| Gives way | What happens under the tune. "some" is about 6 dB softer. "often" is about 12 dB softer, and plays only on beats. "plays in the gaps" is silent until the tune rests, and stops when the tune comes back. |
| Accents | Which beats are louder. "downbeat" is the first note of the bar, "backbeat" is beats two and four, and "offbeats" is between the beats. |
| Notes | Holds each note until the next, or plays it short |
| Range | Moves the part down or up an octave |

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
| "softer" | Every note about 6 dB softer, as Gives way "some" is |
| "thinned" | Only notes on a beat |
| "head only" | The first bar of every two |
| "muted" | Very short notes, as a palm mute |
| "hits" | Only the first note of each bar, wherever it falls, cut short |

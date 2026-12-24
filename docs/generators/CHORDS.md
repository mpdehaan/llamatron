# Chords

A Chords generator moves a part to different chords, so one bar can become a
whole section. It can also build chords from single notes and voice them
smoothly.

## Modes

| Mode | What it does |
| --- | --- |
| Voicing | Voices chords smoothly and does not move them. This is the default. |
| Progression | Moves the part through a list of chords |
| Follow Progression | Moves the part to the chords another track plays |
| AutoChord | Turns single notes into chords |

Drum voice patterns are not changed. Drum tracks, of one drum or a kit, and
their clips have no Chords tab.

## Applying the Generator

Turn on the Chords tab of a clip or a track, or add a Chords generator to its
Generators field.

| Demo | What it shows |
| --- | --- |
| `examples/learning/06_chord_progression_generator.yml` | Three one-bar patterns through five progressions |
| `examples/learning/07_blues_chords.yml` | A twelve-bar blues |
| `examples/learning/05_voice_leading.yml` | The same chords in root position, inverted by hand and voice-led |
| `examples/learning/22_follow_chords.yml` | A band following one muted chord track |

## Settings

![The Chords tab of a track](../screenshots/chords.png)

| Setting | Mode | What it does |
| --- | --- | --- |
| Mode | All | How chords are chosen |
| Every | Progression | How long each chord lasts. The default is `1 bar`. |
| Chords | Progression | The chords, written in the [chord editor](#chord-editor) |
| Chords from | Follow Progression | The track to follow |
| Chord | AutoChord | The chord to build. The default, From scale, uses the clip's scale. The others are Major, Minor, Augmented, Diminished and Power. |
| Note on top | AutoChord | Puts the written note at the top of the chord, so that a melody stays the same. It is off by default. |
| Voice leading | All | Voices each chord close to the one before. See [Voice Leading](#voice-leading). It is on by default in Voicing mode only. |
| Lowest octave, Highest octave | All | The range chords are voiced in. A chord that does not fit plays as written. |
| Keep the root in the bass | All | Voices only the notes above the lowest one. It is off by default. |
| Restart | All | When it starts over. See [Restart](../GENERATORS.md#restart). |

## Progression

Write the part as it plays on chord I, and set Mode to Progression. Every
note of the part moves with each chord, so the part may contain several
chords. The progression repeats for as long as the clip plays.

### Chord Movement

Chords are degrees of the scale. In C major, a C major figure moved to 6 plays
A minor. In C minor, the same progression is minor.

A degree with a sharp or flat moves the figure by semitones, so it keeps its
own sound. This is how to make a borrowed chord such as ♭VII, which is B♭
major in C major.

Notes outside the scale keep their distance from the scale. A figure written
as `dom7` is a dominant seventh on every chord.

### Chord Editor

The chord editor writes a progression of 1 to 32 chords, each a degree of the
scale with its inversion, its kind of chord, its tensions and a scale to
borrow it from, or one of 24 named progressions, such as Pop or Andalusian.
Press `ENTER` on Chords, with Mode set to Progression, to open the editor on
a page of its own. Chords shows `set` once a progression is written, and
`(none)` before that, when chord I plays alone.

The editor sums up the chord under the cursor, such as "chord 1: in G Major,
the chord on 1 is G Major (G B D)". Under the summary stand the chords'
numbers, a gauge of their degrees, their numerals and names, and a line for
each part of a chord: the degree, `#/b`, Quality, Tens., Scale and Inv.

| Key | What it does |
| --- | --- |
| Up, Down | Move between the lines |
| Left, Right, `Home`, `End` | Move along the chords |
| A digit | Types a degree. On Inv., chooses that inversion, and `0` none. |
| `[`, `]` | Step the part. The sharp or flat and the inversion go from the last choice round to the first, and the other parts stop at their ends. |
| `Space` | Steps the part on |
| A click | On `#/b` or Inv., opens the part's choices in a list under the cell. Clicking a choice writes it. |
| `ENTER` | On Quality, Tens. or Scale, opens the [Chord dialog](../PATTERNS.md#chord-dialog) on the chord. OK keeps the choice, and `ESC` puts the chord back. A double click does the same. |
| `Bksp` | Clears the part |
| `I` | Inserts a chord |
| `D` | Removes a chord |
| `H` | Pick progression: chooses one of the 24 named progressions, in two tabs, "Pop and rock" and "Blues, jazz, folk and more", and writes it in the song's scale |

### Chords Outside the Scale

A chord of a progression can be borrowed from another scale on the song's
root. In C major, chord 6 borrowed from Minor is A flat major. A chord's kind
can also change, so that in C major, chord 3 is E major in place of E minor.
Tensions add `b9`, `9`, `#9`, `11`, `#11`, `b13` and `13`.

## Follow Progression

Use this to write a song's chords once and have every part follow them.

1. Put the chords on a track of their own, and mute it with `M` on its name
   on Arrange. Write a chord on each step, or use a Chords generator in
   Progression mode.
2. Write each other part as it plays on chord I. Every note of the part
   moves with the chord track, so the part may contain several chords.
3. Turn on the Chords tab of those clips in Follow Progression mode, and
   choose the chord track with Chords from.

Each note moves to the chord that started most recently. If that chord is
outside the scale, such as E major in A minor, the figure's third, fifth and
seventh change to match it.

Nothing moves before the first chord, or in a scene where the chord track has
no clip. Tracks cannot follow each other.

## Voice Leading

Chords in root position jump. With Voice leading, the first chord plays as
written, and each one after uses the inversion and octave that moves its notes
least. After C, G plays with its B at the bottom. Single notes do not change.

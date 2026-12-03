# Chords

A Chords generator moves a part to different chords, so one bar can become a
whole section. It can also build chords from single notes and voice them
smoothly.

![A Chords generator's settings](../screenshots/chords_generator.svg)

## Modes

| Mode | What it does |
| --- | --- |
| Voicing | Voices chords smoothly and does not move them. This is the default. |
| Progression | Moves the part through a list of chords |
| Follow Progression | Moves the part to the chords another track plays |
| AutoChord | Turns single notes into chords |

Drum (Single Voice) patterns are not changed. Kit tracks and their clips have
no Chords tab.

## Applying the Generator

Turn on the Chords tab of a clip or a track, or add a Chords generator to a
chain. [Concepts](../CONCEPTS.md#chord-progressions) walks through making a
progression.

| Demo | What it shows |
| --- | --- |
| `examples/learning/06_chord_progression_generator.yml` | Three one-bar patterns through five progressions |
| `examples/learning/07_blues_chords.yml` | A twelve-bar blues |
| `examples/learning/05_voice_leading.yml` | The same chords in root position, inverted by hand and voice-led |
| `examples/learning/22_follow_chords.yml` | A band following one muted chord track |

## Settings

| Setting | Mode | What it does |
| --- | --- | --- |
| Name | All | Renames it, with `ENTER` |
| Mode | All | How chords are chosen |
| Every | Progression | How long each chord lasts. The default is `1 bar`. |
| Chords | Progression | The chords. `ENTER` opens the [chord editor](#chord-editor). |
| Chords from | Follow Progression | The track to follow |
| Chord | AutoChord | The chord to build. The default, From scale, uses the clip's scale. The others are Major, Minor, Augmented, Diminished and Power. |
| Note on top | AutoChord | Puts the written note at the top of the chord, so that a melody stays the same. It is off by default. |
| Voice leading | All | Voices each chord close to the one before. See [Voice Leading](#voice-leading). It is on by default in Voicing mode only. |
| Lowest octave, Highest octave | All | The range chords are voiced in. A chord that does not fit plays as written. |
| Keep the root in the bass | All | Voices only the notes above the lowest one. It is off by default. |
| Restart | All | When it starts over. See [Restart](../GENERATORS.md#restart). |

## Progression

Write a figure over chord I, and set Mode to Progression. The progression
repeats for as long as the clip plays.

### Chord Movement

Chords are degrees of the scale. In C major, a C major figure moved to 6 plays
A minor. In C minor, the same progression is minor.

A degree with a sharp or flat moves the figure by half steps, so it keeps its
own sound. This is how to make a borrowed chord such as ♭VII, which is B♭
major in C major.

Notes outside the scale keep their distance from the scale. A figure written
as `dom7` is a dominant seventh on every chord.

### Chord Editor

![The chords of a progression, as numerals and names in the song's
scale](../screenshots/chords_editor.svg)

Each column is a chord, with its Roman numeral and its name in the song's
scale. Upper case is major, lower case is minor and ° is diminished.

| Key | What it does |
| --- | --- |
| Arrows | Move between chords and rows |
| `[`, `]` | Change the degree, or step through the choices of a row |
| Digits | Type a degree or an inversion |
| `ENTER` on Quality, Tens. or Scale | Opens the [Chord Selector](../PATTERNS.md#chord-selector) |
| `Bksp` on those rows | Clears the choice |
| `I`, `D` | Inserts or removes a chord. There can be 1 to 32. |
| `H` | Chooses from 24 named progressions, such as Pop or Andalusian |

`Inv.` set to 1 moves each chord's lowest note up an octave, and 2 moves two.

### Chords Outside the Scale

| Row | What it does |
| --- | --- |
| Scale | Borrows the chord from another scale on the song's root. In C major, chord 6 with "Minor" is A flat major. |
| Quality | Changes the kind of chord. In C major, chord 3 is E minor, and with `M` it is E major. |
| Tens. | Adds tensions: `b9`, `9`, `#9`, `11`, `#11`, `b13` and `13` |

## Follow Progression

Use this to write a song's chords once and have every part follow them.

1. Put the chords on a track of their own, and turn on its Mute in the track
   editor. Write a chord on each step, or use a Chords generator in
   Progression mode.
2. Write each other part as a figure over chord I.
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

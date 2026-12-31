# Chords

A Chords generator moves a part to the chords another track plays, so one bar
can become a whole section. It can also build chords from single notes. To play
the chords closer together, use a Style with
[Voice leading](STYLE.md#voice-leading).

## Modes

| Mode | What it does |
| --- | --- |
| AutoChord | Turns single notes into chords. This is the default. |
| Follow Progression | Moves the part to the chords another track plays |

Drum voice patterns are not changed. Drum tracks, of one drum or a kit, and
their clips have no Chords.

## Applying the Generator

Turn on Chords on a clip or a track. See
[Generators](../GENERATORS.md#using-a-generator).

Open `examples/learning/22_follow_chords.yml` to hear a band follow one muted
chord track.

## Settings

![The window Chords of a track](../screenshots/chords.png)

| Setting | Mode | What it does |
| --- | --- | --- |
| Mode | All | How chords are chosen |
| Chords from | Follow Progression | The track to follow |
| Follow by | Follow Progression | How the notes move to each chord. "scale steps" is the default and moves them along the scale. "half steps" moves every note by the same number of half steps. |
| Chord | AutoChord | The chord to build. The default, Triad from scale, uses the clip's scale. The others are Major, Minor, Augmented, Diminished and Power. |
| Note on top | AutoChord | Puts the written note at the top of the chord, so that a melody stays the same. It is off by default. |

## Follow Progression

Use this to write a song's chords once and have every part follow them.

1. Put the chords on a track of their own, and mute it with `M` on its name
   on Arrange. Write each chord on its step.
2. Write each other part as it plays on chord I. Every note of the part
   moves with the chord track, so the part may contain several chords.
3. Turn on Chords on those clips in Follow Progression mode, and
   choose the chord track with Chords from.

Each note moves to the chord that started most recently. If that chord is
outside the scale, such as E major in A minor, the figure's third, fifth and
seventh change to match it.

With Follow by set to "half steps", a riff has the same shape on every chord,
even where some of its notes are then outside the scale. Its third, fifth and
seventh still change to those of the chord.

Nothing moves before the first chord, or in a scene where the chord track has
no clip. Tracks cannot follow each other.

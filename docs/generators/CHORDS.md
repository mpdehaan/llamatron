# Chords

Chords does two jobs, and both save writing. In the mode AutoChord, a chord
part is written as a line of single notes: Chords builds a chord on each
written note, so in C major the four notes C, A, F and G become the chords C,
A minor, F and G. In the mode Follow Progression, a song's chords are written
once, on one track, and every other part moves with them, so that one bar of a
bass riff becomes a whole section, and a change to the progression is a change
to one track.

![The window Chords of a track](../screenshots/chords.png)

## Using Chords

Open Chords on a clip or on its track
([Generators](../GENERATORS.md#using-a-generator)), turn it on, and choose a
Mode. Drum tracks and their clips have no Chords.

| Mode | What it does |
| --- | --- |
| AutoChord | Builds a chord on every single note. See [AutoChord](#autochord). |
| Follow Progression | Moves the part to the chords that another track plays. See [Follow Progression](#follow-progression). |

## AutoChord

AutoChord is the quickest way to sketch a progression. Since its chords come
from the clip's scale unless another kind is chosen, they stay in key when the
scene or the song changes scale. Chords that are written out in full are left
as they are.

| Setting | What it does |
| --- | --- |
| Chord | The chord to build. Triad from scale uses the clip's scale, so every chord stays in key. The others are Major, Minor, Augmented, Diminished and Power. |
| Note on top | Puts the written note at the top of the chord, so that a melody stays the melody |

## Follow Progression

With Follow Progression, a bass riff or a lead line is written as it would be
played over the first chord of the key, and Chords moves it to whichever chord
the chord track is playing at that moment.

1. Put the chords on a track of their own, each chord on the step where it
   starts. Mute the track if it should not be heard.
2. Write each other part as it plays on chord I.
3. Turn on Chords on those clips, in the mode Follow Progression, and choose
   the chord track with Chords from.

| Setting | What it does |
| --- | --- |
| Chords from | The track whose chords to follow |
| Follow by | How the notes move to each chord. "scale steps" moves them along the scale. "half steps" moves every note by the same number of half steps, so a riff has the same shape on every chord. |

Each note moves to the chord that started most recently. If that chord is
outside the scale, such as E major in A minor, the part's third, fifth and
seventh change to match it.

Nothing moves before the first chord, or in a scene where the chord track has
no clip, and two tracks cannot follow each other. To hear a whole band follow
one muted chord track, open `examples/learning/22_follow_chords.yml`.

## With Other Generators

Chords runs before the other generators, so they work on the chords that it
makes. A line of single notes can in this way become a strummed guitar part
through [Style](STYLE.md), or an arpeggio through the [Arp](ARPEGGIATOR.md),
and a part that follows a chord track can be played as a walking bass.

Block chords built on a line of roots leap from one to the next as the line
moves. [Voice Leading](STYLE.md#voice-leading), in Style, smooths that out.

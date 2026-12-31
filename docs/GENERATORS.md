# Generators

With generators a part is written simply, and llamatron plays it the way a
musician would. Four chords, one to a bar, are enough: a generator plays
them as an arpeggio, as a strummed guitar, as stride piano or as a walking
bass. The pattern still contains only the four chords, so
when one of them changes the whole part follows, and there is no need to
write out, or later repair, the hundred notes that the listener hears.

Because a generator belongs to a clip or a track and not to the pattern, the
same pattern can be played plainly in the verse and as a busy arpeggio in the
chorus. There are four generators, and each has a page of its own:

| Generator | What it does | Demo |
| --- | --- | --- |
| [Chords](generators/CHORDS.md) | Builds a chord on every single note, or moves a part to the chords of another track | `examples/learning/22_follow_chords.yml` |
| [Style](generators/STYLE.md) | Plays chords as a guitar, keyboard or band part, or voices them smoothly | `examples/learning/21_guitarify.yml`, `examples/learning/05_voice_leading.yml` |
| [Arp](generators/ARPEGGIATOR.md) | Plays a chord one note at a time | `examples/learning/11_sailor_arpeggiator.yml` |
| [Timing](generators/TIMING.md) | Plays chosen steps early, late, short or sliding | `examples/learning/12_acid_glide.yml` |

## Using a Generator

Both a track's page and a clip's page have the buttons Chords, Arp, Style and
Timing, and each opens the window of one generator, where it is turned on and
set up.

![The window Arp of a track, turned on](screenshots/arp.png)

Where a generator is turned on decides how much of the song it plays on. On a
track it plays on every clip of that track, which suits a part that is always
played one way, such as a guitar that always strums. On a clip it plays on
that clip only, and it is used in place of the track's generator of the same
kind, so one section can break from what the rest of the track does.

## The Order They Run In

A clip can use several generators at once, and they always run in the same
order, **Chords, Style, Arp, Timing**, each working on what the one before it
made. That order is what makes them useful together: Chords can build chords
from a melody of single notes, Style can then voice those chords so that they
move smoothly, the Arp can play the voiced chords a note at a time, and Timing
can make every third note of the arpeggio slide.

## Time Settings

Wherever a generator asks for a length of time, such as the Arp's Step, the
choice runs from 1/64 to 16 bars, triplet and dotted lengths included.
`(from pattern)` uses the pattern's step size, so the generator keeps up when
the pattern changes.

## Rows of Steps

[Timing](generators/TIMING.md) and the [Arp](generators/ARPEGGIATOR.md#offsets)'s
Offsets each have a short row of 1 to 16 steps, which repeats from the start
of the clip for as long as the clip plays. The row does not have to be as long
as the bar, and the interesting results come when it is not: a row of 5 or 7
steps over a bar of 16 falls in a new place each time around, which keeps a
simple pattern from sounding like a loop. `I` inserts a step in a row and `D`
removes one.

## Chance

Some settings choose at random, such as the Arp's order `random`. Those
choices are made once each time the song plays or exports, and then stay the
same for that whole play. A song therefore never plays quite the same way
twice, yet while it plays, an edit changes only what was edited.

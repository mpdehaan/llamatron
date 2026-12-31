# Timing

Timing gives a part feel. A pattern written on a grid plays every note exactly
on its step and at its full length, which is right for some music and stiff
for most. Timing takes chosen steps and plays their notes a
little early, a little late, cut short, or slid into the note that follows, so
a snare can push ahead of the beat, a bass can sit behind it, and an acid line
can get its slides, all without moving a note in the pattern.

![The window Timing of a track](../screenshots/timing.png)

## Using Timing

Open Timing on a clip or on its track
([Generators](../GENERATORS.md#using-a-generator)). It has four boxes, one for
each thing it can do to a note, and any of them can be on together:

| Box | What it does to a note on a step that is on |
| --- | --- |
| Rush | Plays it early |
| Drag | Plays it late |
| Shorten | Plays it short |
| Glide | Slides it into the next note |

Each box has a row of steps. Turn the box on, and then turn on the steps whose
notes it should change, since none is on at first. The settings are the same
in every box:

| Setting | What it does |
| --- | --- |
| Step length | How long each step of the row is. |
| Amount | How much. Rush and Drag move a note by up to half a step. Shorten leaves 10% to 95% of the note. Glide sets how long the slide takes, from 1/256 to 1/16. |
| Steps | How many steps the row has, from 1 to 16. |

The row repeats from the start of the clip, and it does not have to be as long
as the bar. A row of 5 or 7 steps falls in a new place each bar, so the slides
and short notes keep shifting against the pattern. This can be heard in
`examples/learning/12_acid_glide.yml`, which has slides and short notes in
rows of 5, 7 and 3 steps.

Rush and Drag work on top of the song's [groove](../GROOVES.md), so a swung
part can still be pushed or pulled. A note that has both a Rush and a Drag
moves by the difference between them.

# Timing

Timing plays notes on chosen steps early, late, short or sliding into the next
one.

## Applying the Generator

Open [Timing](../GENERATORS.md#using-a-generator) on a clip or a track, and turn on
Rush, Drag, Shorten or Glide with the switch in its heading. Then turn on steps in
its row. Each is a generator of its own, so any of them can be on together. While
one of them is on, the button Timing is lit.

Open `examples/learning/12_acid_glide.yml` to hear slides and short notes in
rows of 5, 7 and 3 steps.

## Rows

| Row | What it does to a note on a step that is on |
| --- | --- |
| Rush | Plays it early |
| Drag | Plays it late |
| Shorten | Plays it short |
| Glide | Slides it into the next note |

No steps are on by default. Click a step at the bottom of a box to turn it on or
off. [Rows of Steps](../GENERATORS.md#rows-of-steps) lists the keys.

## Settings

![The window Timing of a track](../screenshots/timing.png)

Rush, Drag, Shorten and Glide each have a box with the same settings.

| Setting | What it does |
| --- | --- |
| Step length | How long each step of the row is. By default it is `(from pattern)`. |
| Amount | How much. Rush is 15% of a step by default and Drag is 20%, and both go up to half a step. Shorten is 70% of the note by default, from 10% to 95%. Glide is 1/128 by default, from 1/256 to 1/16. |
| Steps | How many steps the row has, from 1 to 16. The default is 4. New steps are off. |

A note with both Rush and Drag moves by the difference. A note with both Glide
and Shorten glides and is not shortened. The first note of a clip cannot play
before the clip starts. Rush and Drag add to the groove.

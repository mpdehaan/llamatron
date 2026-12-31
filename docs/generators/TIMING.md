# Timing

Timing plays notes on chosen steps early, late, short or sliding into the next
one.

## Applying the Generator

Open [Timing](../GENERATORS.md#using-a-generator) on a clip or a track, and turn on
Rush, Drag, Shorten or Glide with the switch in its heading. Then turn on steps in
its row. Each is a generator of its own, so any of them can be on together. While
one of them is on, the clip's button Timing is lit, and a round light after the
name of the track's tab is filled.

Open `examples/learning/12_acid_glide.yml` to hear slides and short notes in
rows of 5, 7 and 3 steps.

## Rows

| Row | What it does to a note on a step that is on |
| --- | --- |
| Rush | Plays it early |
| Drag | Plays it late |
| Shorten | Plays it short |
| Glide | Slides it into the next note |

No steps are on by default. [Rows of Steps](../GENERATORS.md#rows-of-steps)
describes how to edit them.

## Settings

![The Timing tab of a track](../screenshots/timing.png)

Each row has a column of its own, headed by its name, such as RUSH, and its
switch. The arrow at the right edge shows the next row's column, and the arrow
at the left edge the one before.

| Setting | What it does |
| --- | --- |
| Rush step, Drag step, and so on | How long each step of the row is. By default it is `(from pattern)`. |
| Rush amount, Drag amount, and so on | How much. Rush is 15% of a step by default and Drag is 20%, and both go up to half a step. Shorten is 70% of the note by default, from 10% to 95%. Glide is 1/128 by default, from 1/256 to 1/16. |
| Rush steps, Drag steps, and so on | The row of steps. `ENTER` edits it on a page of its own ([Rows of Steps](../GENERATORS.md#rows-of-steps)). |

A note with both Rush and Drag moves by the difference. A note with both Glide
and Shorten glides and is not shortened. The first note of a clip cannot play
before the clip starts. Rush and Drag add to the groove.

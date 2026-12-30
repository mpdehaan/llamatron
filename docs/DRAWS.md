# Draws

A draw is a short list of numbers that changes a pattern's notes or velocities
each time it plays. Each step that uses a draw takes the next number and adds
it.

| To make | Use a draw of |
| --- | --- |
| Every other hit louder | 0 and 20, on velocity |
| A line that climbs a step at a time | 0, 1, 2 and 3, on notes |
| A twelve-tone row | 0 to 11 with the serial direction, on notes |

Each song has eight draws, AD to HD.

Open [`examples/learning/28_draws.yml`](../examples/learning/28_draws.yml) to
hear them.

## Draw Page

Click Draws in the top bar, or press `Ctrl+D`, to list the draws, AD to HD.
Press `ENTER` on one, or click it, to open its page.

![The page of the draw AD](screenshots/draw.png)

| Setting | Default | What it does |
| --- | --- | --- |
| Direction | forward | The order in which numbers are taken. See [How a Draw Moves](#how-a-draw-moves). |
| Slots | 8 | How many numbers the draw can have |

The page shows the draw's numbers in a row of slots under its settings. Press
Down from Slots to go to them, or click one.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the slots |
| Digits | Type the slot's number |
| `-` | Makes the number negative, or positive again. Type it first for a new negative number. |
| `[`, `]` | Step the number down or up |
| `ENTER` | Asks for the number in a box. A double click does also. |
| `Bksp` | Empties the slot. A right click does also. |
| `I` | Inserts an empty slot, up to 64 slots |
| `D` | Removes a slot, down to 1 |

A number is from -99 to 99. Each edit is one undo step, and one `Ctrl+Z` takes
back every step of `[` and `]` you took on a slot since the cursor came to it.

## How a Draw Moves

| Direction | Which number is next |
| --- | --- |
| forward, reverse_a, reverse_b, alternate, pendulum, random, brownian, eitherway | The same order as a pattern's steps in that direction |
| serial | Each slot once in a random order, then each again in a new order |
| any | A slot at random every time |

Empty slots are skipped. A draw of 0, empty and 5 gives 0, 5, 0, 5.

Every track that uses a draw takes numbers from the same list. A draw continues
from scene to scene.

## A Draw on a Step

Once a draw has a number in it, a pattern's notes have three settings for it, in
the part Draws of [Edit note](PATTERNS.md#edit-note) and in the box Draws
[under the notes](PATTERNS.md#boxes-under-the-notes).

| Setting | What a step does |
| --- | --- |
| Note+=AD | Adds the next number to the note, along the scale, or subtracts it. Only for melodic patterns. |
| Vel+=AD | Adds the next number to the velocity, or subtracts it |
| Reset AD | Goes back to the first slot before this step |

In the box, press `Space` or `ENTER` to change a Note+= or Vel+= step between
`+`, `-` and blank. In Edit note the same choices are add, subtract and
`(none)`.

A step that uses one draw for both its note and its velocity takes one number
for both. A step that is silenced by probability still takes its number.

## Reset Draws on a Scene

The Reset Draws tab on the Scene page sends draws back to their first slot, so
that a verse starts the same way each time. A scene resets a draw when it
first starts, and not on its repeats.

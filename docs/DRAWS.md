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

Click the fourth sidebar mode, or press `Ctrl+D`, to list the draws, AD to HD.
Press `ENTER` on one, or click it, to open its page.

![The page of the draw AD](screenshots/draw.png)

| Setting | Default | What it does |
| --- | --- | --- |
| Direction | forward | The order in which numbers are taken. See [How a Draw Moves](#how-a-draw-moves). |
| Slots | 8 | How many numbers the draw can have |
| Value Min | -99 | The lowest number allowed. Lower ones are raised to it. |
| Value Max | 99 | The highest number allowed. Higher ones are lowered to it. |
| Conditions redraw | off | Whether a condition takes a new number. See [Draws in Conditions](#draws-in-conditions). |

The page shows the draw's numbers in a row of slots under its settings. Press
Down from Conditions redraw to go to them, or click one.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the slots |
| Digits | Type the slot's number |
| `-` | Makes the number negative, or positive again |
| `[`, `]` | Step the number down or up |
| `Space`, `ENTER` | Switch the slot between empty and 0, or the number nearest 0 that Value Min and Value Max allow |
| `Bksp` | Empties the slot. A right click does also. |
| `I` | Inserts an empty slot, up to 64 slots |
| `D` | Removes a slot, down to 1 |

A number stays between Value Min and Value Max. Each edit is one undo step, and
one `Ctrl+Z` takes back every step of `[` and `]` you took on a slot since the
cursor came to it.

## How a Draw Moves

| Direction | Which number is next |
| --- | --- |
| forward, reverse_a, reverse_b, alternate, pendulum, random, brownian, eitherway | The same order as a pattern's steps in that direction |
| serial | Each slot once in a random order, then each again in a new order |
| any | A slot at random every time |

Empty slots are skipped. A draw of 0, empty and 5 gives 0, 5, 0, 5.

Every track that uses a draw takes numbers from the same list. A draw continues
from scene to scene.

## Use Draws

Once a draw has a number in it, the Use Draws section of a pattern's Grid
shows three rows for it.

| Row | What a step does |
| --- | --- |
| Note+=AD | Adds the next number to the note, along the scale, or subtracts it. Only for melodic patterns. |
| Vel+=AD | Adds the next number to the velocity, or subtracts it |
| Reset AD | Goes back to the first slot before this step |

Press `Space` or `ENTER` to change a Note+= or Vel+= step between `+`, `-` and
blank.

A step that uses one draw for both its note and its velocity takes one number
for both. A step that is silenced by probability or a condition still takes
its number.

## Draws in Conditions

Stop When, Restart When and Mute When can test a draw, so the numbers decide
what plays.

By default, a condition uses the last number taken. Turn on Conditions redraw
to make it take a new one. All conditions and rows of one step use the same
number.

In an example scenario, a hi-hat has Vel+=CD on its steps and Mute When CD =
0. It is silent each time it takes a 0.

## Statements About the Draws

| Statement | True when |
| --- | --- |
| `ignored` | Never |
| `AD < 4` | AD is less than 4. The comparisons are `<`, `<=`, `=`, `>=`, `>` and `!=`. |
| `AD odd`, `AD even` | AD is odd, or even |
| `AD % 3 = 0` | The remainder of AD divided by 3 is 0. The operators are `+`, `-`, `%`, `*` and `/`. |
| `AD + BD > CD` | A draw can be used in place of any number |

Division rounds down. A statement that divides by a draw at 0 is false: with
BD at 0, a step with Mute When `AD % BD = 0` plays. The number after `%` or
`/` is never 0: `[` and `]` go from 1 to -1 and back, and a 0 typed becomes 1.

[Stop When, Restart When and Mute
When](PATTERNS.md#stop-when-restart-when-and-mute-when) describes what each
one does.

## Reset Draws on a Scene and a Clip

The Reset Draws tab on the Scene page and the clip page sends draws back to
their first slot, so that a verse starts the same way each time. A scene
resets a draw when it first starts, and not on its repeats. A clip resets a
draw when it starts, on the scene's first play only.

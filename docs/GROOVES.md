# Grooves

A groove moves notes slightly early or late, as swing does. It works in
playback and in every export.

## Choosing a Groove

Choose a groove for the whole song on the Song page. Choose another for one
scene or track on its own page, or `off` to play it straight.

A track's groove is used before the scene's, and the scene's before the
song's. `off` on either always plays straight. A kick track set to `off` stays
straight in a swung scene.

## Factory Grooves

| Groove | What it does |
| --- | --- |
| `none` | Plays straight. This is the default for a new song. |
| `swing 54`, `swing 58`, `swing 62`, `swing 66` | Swings sixteenths, lightly to heavily |
| `8th swing 58`, `8th swing 66` | Swings eighths |
| `push` | Plays the off-beat sixteenths early |

Factory grooves cannot be changed. Copy one with `C` to make a version that
can.

## Grooves Page

Press `V` on the main screen.

![The Grooves page](screenshots/grooves.svg)

| Key | What it does |
| --- | --- |
| `A` | Adds a groove and opens it |
| `ENTER` | Opens the groove |
| `C` | Copies the groove |
| `N` | Renames it |
| `M` | Moves it. `↑↓` carry it and `ENTER` drops it. |
| `S` | Sorts the grooves by name |
| `Bksp` | Deletes it, once nothing uses it |

## Groove Editor

![The groove editor](screenshots/groove_editor.svg)

A groove is a row of cells. By default there are sixteen, each a sixteenth
note long. Each cell's number moves the notes in it, as a percentage of the
cell. `+` plays late and `-` plays early. `16` on every second sixteenth is
58% swing, and `32` is the triplet feel of 66%.

| Key | What it does |
| --- | --- |
| Left, Right | Move between cells |
| Digits | Type an amount, from -50 to 50 |
| `[`, `]` or Up, Down | Change the amount by one |
| `I`, `D` | Insert or remove a cell. A groove has 1 to 32. |
| `S` | Changes the length of a cell to a 32nd, sixteenth, eighth or quarter note |
| `N` | Renames the groove |

The row repeats from the start of each scene. A pattern's step size and
direction do not change it. A note keeps its length when it moves, and its CC
values move with it.

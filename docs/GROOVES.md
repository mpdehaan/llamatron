# Grooves

A groove moves notes slightly early or late, as swing does. It works in
playback and in every export.

## Choosing a Groove

Choose a groove for the whole song on the [Song Settings](MODEL.md#song-settings) tab.
Choose another for one scene or track on its own page, or `(no groove)` to play
it straight. Dragging a groove from the sidebar onto a scene, a track's name or
Arrange's top left corner, which is the song's, also sets its Groove.

A track's groove is used before the scene's, and the scene's before the
song's. `(no groove)` on either always plays straight: a kick track set to it
stays straight in a swung scene, and a scene set to it plays its tracks with
grooves of their own straight too.

## Factory Grooves

| Groove | What it does |
| --- | --- |
| `(no groove)` | Plays straight. This is the default for a new song. |
| `swing 54`, `swing 58`, `swing 62`, `swing 66` | Swings sixteenths, lightly to heavily |
| `8th swing 58`, `8th swing 66` | Swings eighths |
| `push` | Plays the off-beat sixteenths early |

Factory grooves cannot be changed. Copy one with `Ctrl+C` or the Copy button under
its page to make a version that can. A copy of `8th swing 58` is named
`8th swing 58 (2)`, and the next copy `8th swing 58 (3)`.

## Grooves List

Click Grooves in the top bar, or press `Ctrl+R`, to list the factory grooves
and the set's own. `(no groove)` is first in the list, and the other grooves
follow by name. The Groove picker of a scene or a track lists them in the same
order, after the song's groove, such as `swing 58 (from song)`. A track shows
`(from scene or song)` there if a scene has a groove of its own.

| Key | What it does |
| --- | --- |
| `ENTER` | Opens the groove. A click opens it also. |
| `Ctrl+N`, or the Add button under the list | Adds a groove and opens it |
| `Ctrl+C` | Copies the groove |
| `N` | Renames it |
| `Bksp` | Deletes it at once. A groove in use is refused, and the dialog lists its uses. |

## Groove Page

![A groove's page](screenshots/groove.png)

A groove is a row of cells. By default there are sixteen, each a sixteenth
note long. Each cell's amount moves the notes in it, as a percentage of the
cell. `+` plays late and `-` plays early. `16` on every second sixteenth is
58% swing, and `32` is the triplet feel of 66%. The page says how long a cell
is, and shows the cells' numbers over their amounts.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the cells |
| `[`, `]` | Step the cell's amount down or up |
| Digits | Type the amount |
| `-` | Makes the amount negative, or positive again. Type it first for a new negative amount. |
| `ENTER` | Asks for the amount in a box. A double click does also. |
| `I` | Inserts a cell with no amount, up to 32 cells |
| `D` | Removes a cell, down to 1 |
| `S` | Cell length: makes the cells the next length of 1/32, 1/16, 1/8 and 1/4, after the last the first |
| `Bksp` | Puts the cells back to a sixteenth note long |

Each edit is one undo step, and one `Ctrl+Z` takes back every step of `[` and
`]` you took on a cell since the cursor came to it. A factory groove's page
says that factory grooves are immutable and copies can be edited, and takes no
edit. The Copy button under a groove's page, or `Ctrl+C` there, copies the
groove.

The row repeats from the start of each scene. A pattern's step size and
direction do not change it. A note keeps its length when it moves, unless the
same pitch plays again first, and its CC values move with it.

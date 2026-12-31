# Patterns

A pattern is a sequence of steps, such as a bass line or a drum beat. Clips
play patterns, and many clips can play the same one.

## Patterns List

Click Patterns in the top bar, or press `Ctrl+P`, to list the set's patterns. A
pattern's icon shows its kind. Where the set has groups, each group's patterns
are under its shaded heading, such as `▾ BASS`, the patterns in no group last
under `▾ UNGROUPED`. `ENTER`, or a click on the `▾` at a heading's left, folds
its group, shown `▸ BASS`, and again opens it. A click on the group's name
only moves the cursor to the heading. While
the search box has text, every group shows the patterns that match it, folded
groups included. Clearing the search folds those groups again.

![A pattern's Details, with the patterns of the group bass
listed](screenshots/pattern_details.png)

| Key on a pattern | What it does |
| --- | --- |
| `ENTER` | Opens the pattern. A click opens it also, and Up and Down then open each pattern they reach. |
| `Ctrl+N`, or the Add button under the list | Adds a melodic pattern by the name typed, in no group, and opens it. By default it is one bar long. |
| `N` | Renames it |
| `Ctrl+C` | Copies it |
| `Ctrl+J`, or the Add Group button under the list | Adds an empty group by the name typed, its heading shown in the list. The pattern stays in its own group. |
| `Bksp` | Deletes it. A pattern no clip plays goes at once. For a pattern clips play, a dialog asks first and says how many clips use it, such as `Used in 3 clips`. Delete also takes the pattern out of those clips, and a clip left with no pattern is deleted. |

The buttons under the list, Add, Copy, Add Group and Delete, do the same as
`Ctrl+N`, `Ctrl+C`, `Ctrl+J` and `Bksp`. Copy is dimmed on a group's heading, which cannot be
copied. A new group's name must differ from every other group's, and
`ungrouped` is reserved for the patterns in no group. An empty group is saved
with the set until a pattern joins it. A group whose last pattern leaves it
goes away.
Drag a pattern onto a cell of Arrange to play it there. Drag a pattern onto a
group's heading, or among the group's patterns, to put it in that group. Drag
it under `UNGROUPED` to take it out of its group. While the pattern is carried,
the heading of the group it would join has a heavy outline. The Copy button
under a pattern's page, or `Ctrl+C` there, copies the pattern shown, and the page
stays open. The Delete button under a pattern's page deletes the pattern shown,
as `Bksp` does in the list. The buttons under the list act on the list's
pattern, and the buttons under the page act on the page's pattern. After a
row is deleted, the cursor goes to the next row of the list, or to the row
before where none follows. Once the list is empty, it goes to the Add button.

| Key on a group's heading | What it does |
| --- | --- |
| `ENTER` or `Space` | Folds the group, or opens it again |
| `N` | Renames the group. A double click on the group's name does the same. |
| `Bksp` | Deletes the group and every pattern in it, after asking. Where clips play them, the dialog warns how many, such as `Warning: patterns are used in 4 clips`, and Delete also takes the patterns out of those clips. |

A pattern made on Arrange or on a clip's page goes in a group named after its
track. A drum pattern is made on Arrange, from a drum track's empty cell.

## Pattern Page

The bar with the llama names the pattern. A pattern opened from the sidebar that
only one track plays has that track there too. The page shows
the pattern's steps on a roll or a kit, by its [kind](#pattern-kinds), with the
settings changed most in a line over them. The Patterns tab of a
[clip's page](CLIPS.md#clip-page) shows a pattern the same way.

| Setting over the notes | What it does |
| --- | --- |
| Steps | The number of steps, from 1 to 4096 |
| Step order | The order the steps play in. See [Play Directions](#play-directions). |
| Time | The pattern's time signature. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. |
| [Chords from](#chords-under-the-notes), [Compare with](#comparing-two-patterns) | On a roll alone, always side by side. A narrow window shows them on a line of their own. |
| Words | On a line of its own, where a [Speech](synths/oscillators/SPEECH.md#words) instrument plays the pattern. |

The button Details, at the right over the fields, opens a window of the pattern's
settings. Each change applies at once, and `ESC`, its X or a click outside closes
it.

| Setting in Details | What it does |
| --- | --- |
| Name | Renames the pattern, with `ENTER`. `N` does the same on the page. |
| Step size | How long a step is. |
| Time signature | The pattern's time signature. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. |
| Entry size | How long a note placed on the roll is. `(one step)` follows the Step size. |
| Step order | The order the steps play in. See [Play Directions](#play-directions). |
| Words | The lines a [Speech](synths/oscillators/SPEECH.md#words) instrument says, the next line each time the pattern plays, or the next word at each note under Note trigger. A new pattern says "test 1 2 3 4". Words cleared in their box say nothing, and `Bksp` on the field gives "test 1 2 3 4" back. Words stands in a column of its own, marked `* Speech synth only` under its box. `ENTER` opens the box to type in, and OK, `ESC` or `Tab` keeps the lines. |

A new pattern copies its Step size and Entry size from the
[Set Defaults](MODEL.md#set-defaults) tab, and its Time signature and Grouping
from the song it is made in. A later change there does not change the pattern.
`Bksp` on one of these four fields copies the value again.

`ENTER` or a click on Steps sets how many steps the pattern has. Down from the
fields goes into the drawing, and Up from the drawing's top comes back.

The line under the fields shows which steps are in view when they do not
fit, such as `steps 1-12 ›`. The view follows the cursor.

On the Roll and the Kit the cursor is a frame around its cell, which shows
inside a long note too. The name of its row and the number of its step are lit,
also where the cursor is in the rows of settings under the notes.

The Roll and the Kit draw the lines between steps in four weights, from the
pattern's time signature and grouping at its step size. A double line is at the
start and the end of a bar. A heavy line starts each group of beats. A thin dark
line starts each beat, and a light grey line is between any other two steps. The
beat is the time signature's note value, such as a quarter in 3/4 or an eighth in
6/8 and 7/8. The table gives the lines with sixteenth-note steps.

| Time signature | Bar lines | Group lines | Beat lines |
| --- | --- | --- | --- |
| 4/4 | steps 1 and 17 | 5, 9, 13 | none |
| 3/4 | 1 and 13 | 5, 9 | none |
| 6/8 | 1 and 13 | 7 | 3, 5, 9, 11 |
| 7/8, counted 2+2+3 | 1 and 15 | 5, 9 | 3, 7, 11, 13 |

Where no grouping is chosen, each meter plays its usual one. In 2/4, 3/4
and 4/4 each beat is its own group. The beats of 6/8, 9/8 and 12/8 go in
threes. 5/8 is counted 3+2, and 7/8 is counted 2+2+3. Other meters of
eighths go in twos, with the last group three where the beats are odd. A
grouping that does not fill the bar plays as the usual one, such as 2+2+3
left on a pattern moved to 3/4.

The legend, shown by the square marked `L` at the top right,
lists the keys that act where the cursor is, as it does on every page.

| Key | What it does |
| --- | --- |
| `M` | [Manipulates](#manipulate) the pattern |
| `N` | Renames the pattern |
| `O` | Loads another pattern of the same kind over this one |
| `L` | [Listens](#listen) to the pattern, or stops |
| `Home`, `End` | Go to the first or last step |
| `ESC` | Goes back |

## Pattern Kinds

A pattern is one of three kinds, and plays only on tracks of its kind. The
kind cannot be changed.

| Kind | What it plays | Its page shows |
| --- | --- | --- |
| Melodic | Notes and chords of a scale | A [piano roll](#piano-roll) |
| Drum voice | One drum, whose notes tune it | A [piano roll](#piano-roll) |
| Drum kit | All the drums of a kit | A [kit](#kit-grid) |

A pattern made from a clip is of its track's kind.

## Piano Roll

A melodic or a drum voice pattern is shown on a piano roll. Each
column is a step, and each row is a note of the scale, or on a drum voice
pattern every note ([Drum Voice Patterns](#drum-voice-patterns)). `E3   3` is the E in octave 3, the
scale's third degree. The rows have the names the scale gives its notes, such
as `Bb` in F Major. The rows stand taller than lines of text, so that a
note reads as a bar. The rows that do not fit the window scroll as the
cursor moves. The line under the roll names the note under the cursor, such
as `Step 1: G1 in G Major, length 1/8`, and the chord that sounds there, such as
`Step 22: Eb5 in G Major, in the chord Eb, length 1/16`.

![The piano roll, on a bass pattern](screenshots/pattern_roll.png)

### Chords under the Notes

The Roll can show the chords that another track plays with a melody or a bass
line. Chords from chooses the track, by its name and the clip's scene, such as
`chords (chorus)`. It starts on `(none)` in every pattern, and `ENTER` lists the
tracks that play chords in the scene. The choice lasts while the set is open. It
changes only what you see, not what plays, and is not saved in the set.

The rows of a chord's notes are shaded for as long as the chord sounds, in every
octave, so you can see which notes belong to it. The line Bar, over the line
Step, gives each bar its number, the chord's name and, where there is room, its
notes, such as `2  Eb  Eb G Bb`. Where the chord changes inside a bar, the
shading and the name change on that step. A chord struck again in the same bar
is named once. Where the track is silent or plays a single note, nothing is
shaded. A chord's note that is not in the scale has a row of its own.

The chords can be written in the track's pattern or built from single notes by
its generator [Chords](generators/CHORDS.md). A chord that the track's
[Style](generators/STYLE.md) or [Arpeggiator](generators/ARPEGGIATOR.md) plays a
note at a time is shown whole.

### The Whole Pattern

Over the Roll, the whole pattern is drawn small, with its number of bars, its
bar lines, its chords' names and all of its notes. The names are of the chords
you wrote in the pattern and, where it has none, of the chords of the track in
Chords from. The part you see in the Roll is light and in a heavy frame, and the
rest is darker. Click anywhere on it to see the steps there, or drag to scroll.
The cursor stays where it is, and the next key that moves it brings its step
back. While the pattern plays, a thin line crosses it. In a window too low for
an octave of rows under it, it is not drawn.

At the right of the Roll, a second map shows all of its rows, from the highest
note to the lowest. A dark band marks each row that has a note, and a line under
each C starts a new octave. The rows you see are light and in a heavy frame.
Click on the map to see the rows there, or drag to scroll, with the cursor
staying as above. Where there is room, the map is wider and names each C, such
as `C3`.

### Comparing Two Patterns

Compare with draws the notes of another pattern behind the ones you are
writing, for example the verse's tune while you write the chorus's. Press
`ENTER` on it or click it to choose from the set's melodic patterns, or drag a
pattern onto it from the sidebar. `Bksp` sets it back to `(none)`.

The other pattern's notes are outlines filled with slanted lines, each at the
time and the pitch where it sounds, even if that pattern has another step size
or scale. Where one of your own notes covers one, that part is not drawn. A
shorter pattern is drawn once, and a longer one only as far as your last step.
The compared notes cannot be clicked or changed here, and they are not heard.
The choice lasts while the set is open and is not saved in it.

### Piano Roll Keys

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the scale |
| `PgUp`, `PgDn` | Move up or down an octave, and scroll the rows as far |
| Mouse wheel | Scrolls the rows, as the map at their right does when you drag on it or click it. The cursor stays where it is, and the next key that moves it shows its row again. |
| `Space` or `ENTER` | Draws a note of the entry size and plays it once, or erases the one under the cursor. While the pattern is [listened to](#listen), the new note is heard on the next repeat. |
| `C` | Opens the [Chord window](#chord-window) for the note under the cursor. On an empty step, it draws a note there first. |
| `I` | Inserts a step before the cursor. Inside a long note, this makes the note one step longer. |
| `D` | Removes the cursor's step. On a long note, this makes the note one step shorter. |
| `[`, `]` | Shorten or lengthen the note under the cursor by a step. A note of one step is shortened to a half and then a quarter of it, never under 1/64. |
| `S` | Makes the note sharp, or natural again if it is sharp |
| `F` | Makes the note flat, or natural again if it is flat |
| `G` | Turns the note's Glide on or off, as its box under [Timing](#timing) does |
| `A` | Turns the note's Accent on or off, as its box under [Velocity](#velocity) does |
| `1` to `9` | Sets how many times the note repeats, its [Ratchet](#timing). `1` turns the repeats off. |
| `X` | Splits the note at the cursor |
| `Bksp` | Erases the note |

Entry size in [Details](#pattern-page) chooses how long new notes are.

| Mouse | What it does |
| --- | --- |
| Click on an empty cell | Draws a note of the entry size |
| Drag from an empty cell | Draws a note that ends at the nearest quarter of a step |
| Right click | Erases the note |
| Drag a note | Moves it to another step or pitch |
| Drag a note's right edge | Makes it, or its whole chord, longer or shorter, to the nearest quarter of a step |

One `Ctrl+Z` takes back every step of `[` and `]` you took on a note since the
cursor came to it.

### Drawing

Each note is one bar from its start to its end, as long as you draw it, and
darker the harder it plays. A new note copies its velocity from the song's
Default velocity, and a later change there does not change the notes already
drawn. A note shorter than a step fills part of the cell. A note goes on for as
long as it sounds, also where a later note starts on another row before it ends.
A later note on the same row ends it. Each note of a chord ends on its own in
the same way. A chord's hollow bar also ends the bar before it on its row,
though the earlier note sounds on.

Where notes overlap, `C` works on the note under the cursor. `[`, `]` and `X`
work on a chord from the row of its written note.

Over a note's right edge, the pointer turns into a left-and-right arrow, and
dragging there makes the note longer or shorter. The note can end a quarter,
a half or three quarters of the way into any step, or at the step's end, and
is never shorter than 1/64. The note can go past later
notes on other rows, and they all sound together. It stops where the next note
on its own row starts, at the pattern's last step, or, once it passes a later
note, at 4 whole notes. `]` stops at the same places. A chord lengthens whole,
as far as the last of its notes can go. A drag past the steps on screen goes on
a step at a time as the pointer moves, and the roll scrolls along with it.

While the pattern plays, a thin glowing line sweeps across the roll at the
moment playing. The line sweeps right to left where the pattern plays
backward. In a direction that chooses its steps as it plays, such as
brownian, the line jumps to each step played and sweeps it left to right.

Drawing a note inside a long note splits the long note, whose rest goes on after
the new note. A dotted note, or one made longer past a later note, ends where
the new note starts instead. Where another note has started between the two, the long note
sounds on under both. A new note takes away every note that starts on a step it
covers, on any row. Drawing on the step a chord starts on moves the chord to the
new row.

A note dragged onto a row outside the scale, such as `D#3`, becomes sharp or
flat, and dragged off it becomes natural again. The rows stay as they are until
you let the button go. A chord's note that has no row shows only then.

| Mark | Meaning |
| --- | --- |
| A hollow bar | Another note of a chord, or the written note of a chord that has an inversion, whose root plays an octave higher |
| Lines down | The start of each step: heavy where a bar starts, thin where a beat starts, faint between |
| A heavy line across | The boundary between two octaves, under each octave's lowest note, over shaded rows too |
| A row such as `D#3` | A note outside the scale, a flat such as `Eb3` in a scale that has flats. The row shows only while a note uses it. |
| A bar marked `G` | A note that grabs its pitch |
| `>` in a circle at the upper left | An accent |
| `k` in a circle at the upper right | A note with keyswitches |
| Dice in a circle at the lower right | A note that uses a [draw](DRAWS.md) |
| A bar of dots | A note with a Probability under 100 |
| A curved line to the next note | A glide. There is no line where the note ends before the next one starts, since it does not slide there. |
| Slanted cuts | A ratchet, one part a repeat |
| Dashed slanted cuts | A ratchet with a Ratchet Offset, each repeat at another pitch |

If the pattern plays in more than one scale, the rows show degrees without
note names.

### Drum Voice Patterns

On a drum voice pattern, the Roll's rows are every note in every octave, such
as `C1`, `C#1` and `D1`, with no degrees. The kick's note is `C1`
([Octave Numbering](MODEL.md#octave-numbering)). A drum voice has no chords, so
`C` does nothing there. Where the track's drum
rings out on its own whatever a note's length, as MechaDrum's does, each note
is drawn one step long. `[`, `]`, `X`, the Entry size field and dragging a
note's right edge are not offered, a drag from an empty cell moves the note it
draws, and the line under the roll gives no gate.

The Roll opens with `C1` as its lowest row and as much of octave 1 above it as
fits. The rows outside octave 1 are lightly shaded, and take notes as the
others do. A set with another [Drum octave](MODEL.md#set-defaults) opens and
shades its drums' rolls by that octave.

## Chord Window

Press `C` on a note of the piano roll to make a chord of it. On an empty step,
`C` puts a note there first, which stays when the window closes.

![The Chord window](screenshots/chord_window.png)

Its five lists are side by side: the chord, its inversion, its doubling, its
tensions and the scale it is borrowed from. Under them are Omit, Bass and Bass
Octave, then the chord's name and notes, and its notes on a keyboard. What each
one does is under [Chords](#chords).

| Key | What it does |
| --- | --- |
| Arrows | Move within a list and between lists. Down from a list's last row goes to Omit, Bass and Bass Octave, and Up goes back. |
| `Tab` | Goes to the next list |
| `Space` on a tension | Turns it on or off |
| `Space` or `ENTER` on a group of scales | Opens its list of scales. Up and Down play the chord from each scale, `ENTER` borrows one, and `ESC` or Left closes the list. |
| `ENTER` on another list, or `ESC` | Closes the window |

A click on a row chooses it. The step has the chord as soon as it is chosen, and
the pattern shows it. The X and a click outside the window also close it, and the
chord stays. Each `Ctrl+Z` takes back one change. Play and Stop leave the window
open, so you can change a chord while you listen.

## Boxes under the Notes

The buttons under the roll, Velocity, Timing, Keyswitch, CCs, Draws and Advanced,
each open a box under the notes with a row for each setting and a column for each
step. Use a box to write the same setting along many steps. One box is open at a time,
and its button is lit. Open it with a click, or with `Space` or `ENTER` on its
button, and close it the same way. Keyswitch is there once the instrument has
keyswitches, and Draws once a draw has numbers in it.

Down from the roll's lowest row goes into the box, and Up from the box's top row
goes back. Where the window is too low for all of the box's rows, the line over
the roll says which are shown, such as `settings 1-2 ▼`, and the rows scroll with
the cursor. A light `/` marks a value the step cannot have. A row shows `▣` when
it is on.

| Row type | Keys |
| --- | --- |
| Number | Digits, `[`, `]`, `ENTER` to type, `Bksp` for the default |
| On or off | `Space` or `ENTER`, `Bksp` for off |
| Choice | `Space` or `ENTER` for the next, `[`, `]`, `Bksp` for none |

`I`, `D` and `C` do what they do on the roll. A click moves the cursor to the
cell clicked. A click on a row that is on or off also turns it, as `Space` does.
A click on a choice opens a list of its values right under the cell. On any
other row a double click does what `ENTER` does. A right click clears the value,
as `Bksp` does. One `Ctrl+Z` takes back every step of `[` and `]` you took on a
cell since the cursor came to it.

In the box Advanced on a clip's page, the line Grab track is one
choice for the whole clip. `Space`, `ENTER` or a click opens the list of tracks,
`[` and `]` step through it, and `Bksp` chooses none.

## Kit Grid

A drum kit pattern is shown as a grid of drum hits. Each row is a
drum, and each column is a step. Several drums can hit on one step. Under the
drums are the [lanes](#kit-lanes) of one of them, always shown.

![The page of a drum kit pattern](screenshots/pattern_kit.png)

The rows are the voices of the track's
[MechaDrum kit](synths/oscillators/MECHADRUM.md#mechadrum-kit), with Cowbell
at the top. When the track plays FluidSynth or a MIDI device, they are the
drums of General MIDI, the lowest note at the bottom.

A hit fills its cell with a box, darker the harder it plays. A `>` in a circle
marks an accent, and a box of dots a hit that does not play every time. A new
hit copies its velocity from the song's Default velocity, as a new note of the
roll does.

The Kit has the two maps of the Roll. The one at the right shows all of the
drums, with a dark band for each drum that has a hit. The one over the grid shows
[the whole pattern](#the-whole-pattern), where the window is high enough for
every drum under it. The cells are the size of the Roll's where every drum fits
at that size, and smaller where not.

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the drums and the lanes |
| `Space` or `ENTER` | Adds a hit at the Default velocity, or removes it |
| `[`, `]` | Make the hit softer or harder |
| `Bksp` | Removes the hit |
| `I` | Inserts a step before the cursor |
| `D` | Removes the cursor's step |
| `PgUp`, `PgDn` | Move to the top drum, or to the [lanes](#kit-lanes) under the drums |
| Mouse wheel | Scrolls the drums, as the map at their right does when you drag on it or click it. The cursor stays where it is, and the next key that moves it shows its row again. |
| `H` | Plays the drum under the cursor |
| Click on an empty cell | Adds a hit at the Default velocity |
| Click on a hit | Moves the cursor to it |
| Drag a hit | Moves it to another step or drum, with its velocity, accent and probability. It replaces a hit that is there already. |
| Right click | Removes the hit |

A drag past the steps on screen scrolls the grid. One `Ctrl+Z` takes back the
whole drag. A click on Track beside the llama opens the kit.

One `Ctrl+Z` takes back every step of `[` and `]` you took on a hit since the
cursor came to it, on its drum or on a lane.

### Kit Lanes

The lanes under the grid show the hits of one drum, the one marked with `❯`.
It is the drum a hit was last put on, by a key, a click or a drag. Moving the
cursor over other drums does not change it.

| Lane | What it does | Keys |
| --- | --- | --- |
| Velocity | How hard the hit is, from 1 to 127 | `[`, `]`, `ENTER` to type, `Bksp` for the song's Default velocity |
| Accent | Adds the track's Accent to the velocity, and is a source of the [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) | `Space` or `ENTER` |
| Probability | How often the hit plays, in percent. Empty is always. | `[`, `]`, `ENTER` to type, `Bksp` for always |

On a step with no hit, `Space` or a click on the Velocity or Probability lane
adds a hit at the Default velocity, and a Velocity, an Accent or a Probability
set there adds one with it. A double click on a lane's number types it. `H` plays
the cursor's drum once, at the velocity of its hit on that step, or at the
song's Default velocity where the step has no hit.

## Listen

`L` plays the pattern over and over until `L` is pressed again. Play at the top
does the same. On a clip's page both play the clip. Stop stops either. The pattern goes on playing
through edits, and each edit is heard on the next repeat. Choosing another
pattern in the sidebar while it plays shows that pattern and plays it in
place of the first, from its first step. A double click on Stop puts the
cursor on the pattern's first step. On the piano roll the view also centers
on the note there, where the first step holds one.

While the pattern plays, the piano roll and the Kit scroll with the play head, so
that it stays in sight, and the cursor stays on its step. Where this scrolling
leaves the cursor off screen, Left puts the cursor on the step the
play head is on, or on the first step once nothing plays. Right instead scrolls
the view back to the cursor. While the pattern goes on playing, the view then
follows
the play head again, so it scrolls away from the cursor once more.

| The pattern | What it plays through |
| --- | --- |
| Opened from a clip | That clip's track |
| Played by a track in the song | The first such track on Arrange, from the left |
| Not played by any track | The [Default Preview Instrument](MODEL.md#song-settings), which by default is the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind |

A pattern opened from a clip plays in that clip's scale. Any other plays in the
scale of the first clip on Arrange that uses it, or in the song's. If the
instrument cannot sound, a message over the page says why.

## Manipulate

Press `M` for a list of ways to transform a pattern, in tabs. Left and Right,
or a click on a tab, show another tab, and `Tab` shows the next one. Type
part of a name to search every tab. `Ctrl+Z` undoes the change.

`(at cursor)` means the cursor's step matters, `(N)` asks for a number, and
`(pattern)` asks for another pattern. In the examples, the steps are A B C D E
F G H and the cursor is on C.

| Tab | Choice | What it does |
| --- | --- | --- |
| Clear | clear all | Clears every step's note, the pattern's length unchanged |
| Clear | clear all except pitch | Clears everything but the notes, which become one step long |
| Clear | clear chords | Clears every chord, leaving its root |
| Clear | clear every Nth step (N) | Makes a rest of every Nth step |
| Clear | crop (at cursor) | Removes every step after the cursor |
| Copy | copy after to end (at cursor) | A B C D E F G H C D E F G H |
| Copy | copy after to start (at cursor) | C D E F G H A B C D E F G H |
| Copy | copy before to end (at cursor) | A B C D E F G H A B C |
| Copy | copy before to start (at cursor) | A B C A B C D E F G H |
| Copy | mirror | A B C D becomes A B C D D C B A |
| Random | humanize velocity (N) | Moves each velocity at random by up to N |
| Random | randomize after (at cursor), randomize before (at cursor) | Shuffles the steps from the cursor on, or up to it |
| Random | randomize all | Shuffles the steps |
| Random | randomize pitches | Shuffles the pitches and keeps the rhythm |
| Random | randomize rhythm | Moves notes among the rests, keeping their order and length |
| Reverse | pivot (at cursor) | Swaps what is before the cursor with what is after it |
| Reverse | reverse after (at cursor), reverse before (at cursor) | Reverses the steps after or before the cursor |
| Reverse | reverse all | Reverses the pattern |
| Reverse | reverse pitches | Reverses the pitches and keeps the rhythm |
| Roll | roll left (at cursor), roll right (at cursor) | Rotates the steps up to the cursor left, so A B C becomes B C A. Rotates those from it right, so C D E F G H becomes H C D E F G. |
| Roll | roll left (N), roll right (N) | Rotates the pattern by N steps |
| Shape | apply voice leading (no octave shift) | Inverts each chord so that its notes move as little as possible from the one before |
| Shape | apply voice leading (octave shift) | The same, and chords can also move by an octave |
| Shape | divide long notes | Repeats a long note on every step it covered |
| Shape | invert melody (at cursor) | Turns the melody upside down around the cursor's note, in the scale the pattern plays in. A pattern that plays in no scale refuses it: `the pattern has no scale`. |
| Shape | join repeated notes | Joins neighboring notes of one pitch into a long note |
| Shape | smooth CCs | Fills the gaps between CC values evenly |
| Shape | smooth velocity | Fills the gaps between velocities evenly |
| Splice | interleave (pattern) | Alternates with another pattern's steps: A w B x C y. After a note three steps long come three steps of the other pattern. |
| Splice | splice (pattern, at cursor), splice after (pattern), splice before (pattern) | Adds another pattern's steps at the cursor, at the end or at the start |
| Splice | split into new patterns (N) | Makes new patterns of N steps each, such as `p1-split-1`. A long note cut by the split starts again in the next pattern. The original stays. |

## A Note's Settings

These are the settings of a note. Its chord is in the
[Chord window](#chord-window), and the others are in the
[boxes under the notes](#boxes-under-the-notes), a row each.

### Velocity

| Setting | What it does |
| --- | --- |
| Velocity | How hard the note plays, from 1 to 127. A new note copies it from the song's Default velocity, and `Bksp` copies it from there again. A step in a file that names no velocity plays at 100. |
| Accent | Adds the track's Accent to the velocity ([Tracks](TRACKS.md)), and is a source of a built-in synth's [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) |

### Timing

| Setting | What it does |
| --- | --- |
| Dot | Makes the note's length dotted or a triplet, shown as `d` and `t` in the box. It does nothing on a note drawn longer than a step. |
| Glide | Slides into the next note, on a synth with glide on. See [Glide and Probability](#glide-and-probability). |
| Ratchet | Repeats the note 1 to 16 times within the step. On a note drawn longer than a step, the last repeat sounds to the note's end. |
| Ratchet Offset | Moves each repeat along the scale by this much, from -24 to 24. In a drum pattern it moves by semitones. |

### Glide and Probability

A step slides only into a note of another pitch right after it, and only when
the track's instrument plays glides: a built-in synth or a MIDI instrument with
its Glide on, or FluidSynth, which always plays them. Glide is off by default.
On a built-in synth, Glide on a step is also a source of the
[Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide), with the synth's Glide on
or off.

A synth that plays one note at a time, with its Glide on, also slides wherever
two notes overlap, such as a note drawn past the next one on the
[Roll](#drawing), without a glide step.

Probability is the chance that a step plays. It is decided again on each
repeat, for each ratchet, and each time the song plays or exports. Edits made
while the song plays do not change what was already decided.

### Chords

Press `C` on a note, and choose in the [Chord window](#chord-window).

| Setting | What it does |
| --- | --- |
| SELECT QUALITY | Builds a chord on the note. `(single note)` plays the note alone. |
| INV. | The inversion, which note is lowest. `1` moves the lowest note up an octave, `2` moves two, and `3` moves three in a chord of four notes or more. |
| DOUBLE | Plays notes again an octave away. See Doubling below. |
| TENS. | The tensions, notes added above the chord, such as `b9` |
| BORROW FROM SCALE | Builds the chord from another scale. In C major, degree 6 with "Minor" and a triad from the scale is A flat major. |
| Omit | Leaves notes out. See below. |
| Bass | Plays a note under the chord. See below. |
| Bass Octave | Also plays the bass an octave lower |

**Named chords** are built from the note and ignore the scale. These are on C:

| Chord | On C |
| --- | --- |
| major | C E G |
| minor | C E♭ G |
| sus2 | C D G |
| sus4 | C F G |
| diminished | C E♭ G♭ |
| augmented | C E G♯ |
| power chord | C G |
| six chord | C E G A |
| minor six chord | C E♭ G A |
| dominant seven | C E G B♭ |
| major seven | C E G B |
| minor seven | C E♭ G B♭ |
| minor-maj seven | C E♭ G B |
| dim seven | C E♭ G♭ A |
| half-diminished | C E♭ G♭ B♭ |
| augmented seven | C E G♯ B♭ |
| aug major seven | C E G♯ B |
| seven sus4 | C F G B♭ |
| add nine | C E G D |
| minor add nine | C E♭ G D |
| dominant nine | C E G B♭ D |
| major nine | C E G B D |
| minor nine | C E♭ G B♭ D |
| dominant eleven | C E G B♭ D F |
| major eleven | C E G B D F |
| minor eleven | C E♭ G B♭ D F |
| dom. thirteen | C E G B♭ D F A |
| major thirteen | C E G B D F A |
| minor thirteen | C E♭ G B♭ D F A |
| octave | C, the C above |
| minor 3rd | C E♭ |
| major 3rd | C E |
| perfect 4th | C F |
| minor 6th | C A♭ |
| major 6th | C A |

The last six are intervals of two notes.

**Scale chords** are built from every other note of the scale. These are on
degree 1 of C major:

| Chord | On degree 1 of C major |
| --- | --- |
| root and fifth from the scale | C G |
| triad from the scale | C E G |
| seventh from the scale | C E G B |
| ninth from the scale | C E G B D |
| eleventh from the scale | C E G B D F |
| thirteenth from the scale | C E G B D F A |

They change with the scale. In C major, a triad from the scale on degree 2 is D
minor. In a scale without seven notes, such as a pentatonic, they sound less
like their names.

**Doubling** on C major, C4 E4 G4:

| Doubling | Plays |
| --- | --- |
| `(none)` | C4 E4 G4 |
| low +8 | C4 E4 G4 C5 |
| all +8 | C4 E4 G4 C5 E5 G5 |
| all -8 | C3 E3 G3 C4 E4 G4 |
| top -8 | G3 C4 E4 G4 |

Doubling is applied after Inversion, and also works on a single note.

**Omit** on C7, C4 E4 G4 B♭4:

| Omit | Plays | Called |
| --- | --- | --- |
| `no3` | C4 G4 B♭4 | C7(no3) |
| `no5` | C4 E4 B♭4 | a shell |
| `no1` | E4 G4 B♭4 | rootless |
| `no35` | C4 B♭4 | root and 7th |
| `no15` | E4 B♭4 | the guide tones |

Tensions are never left out.

**Bass** makes slash chords. On C major in C major, C3 E3 G3:

| Bass | Plays | Chart |
| --- | --- | --- |
| `7` | B2 C3 E3 G3 | C/B |
| `b7` | B♭2 C3 E3 G3 | C/B♭ |
| `5` | G2 C3 E3 G3 | C/G |
| `3` | E2 C3 E3 G3 | C/E |
| `3` with Bass Octave | E1 E2 C3 E3 G3 | C/E, the bass in octaves |

Inversion still changes the chord above the bass.

### Keyswitches

A keyswitch tells a sample library how to play a note, such as sustain or
pizzicato. Set up the slots in the instrument's
[Keyswitch Map](INSTRUMENTS.md#keyswitch-map).

Each slot of the map that is filled in has a row in the box Keyswitch under the
roll. A step can have several slots on. With no slot filled in, there is no
Keyswitch.

Where tracks with different instruments play the pattern, only the slots it uses
already are shown, by number. Open the pattern from a clip to see the slots of
that clip's track. A slot with no note in the map sends nothing.

### CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | Sends a value, from 0 to 127, at the start of the step. A dot sends nothing. |
| Slide | Moves smoothly to the next value, in place of jumping |

Each track chooses the CC number each row sends, in its window
[MIDI CCs](TRACKS.md#midi-ccs). The label shows it, such as `CC 1 (74)`.
`(off)` sends nothing, and `(?)` means the tracks differ.

CC values also work on rests. Probability does not drop them, and ratchets do
not repeat them.

### Draws

[Draws](DRAWS.md) are lists of numbers that change notes and velocities each
time a step plays. The box Draws is there once a draw has numbers in it. See
[A Draw on a Step](DRAWS.md#a-draw-on-a-step).

### Advanced

| Setting | What it does |
| --- | --- |
| Probability | The chance that the step plays, from 0 to 100. The default is 100. See [Glide and Probability](#glide-and-probability). |
| Grab | Plays the note another track played most recently, in place of the step's own. It also works on an empty step. |
| Grab track | The track to grab from, for the whole clip. It is there on a clip's page alone. See [Grabbing Notes](CLIPS.md#grabbing-notes). |

## Play Directions

Set Step order over the pattern's notes, or in its Details.

| Step order | How the steps play |
| --- | --- |
| forward | First step to last |
| reverse a | Step 1, then backward from the last |
| reverse b | Last step to first |
| alternate | Forward, then reverse |
| pendulum | Forward and back without repeating the ends |
| random | Any step |
| brownian | Forward half the time, back a quarter, and the same step a quarter |
| eitherway | Forward or back, equally often |

A step order does not change how long the pattern lasts. Each time the
pattern plays again, in a clip, in a scene with a Repeat or in a scene that
loops, the last five go on from where they were. Launching the scene again
starts the order over.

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

![A pattern's Details tab, with the patterns of the group bass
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

The line over the page names the pattern. A pattern opened from the sidebar that
only one track plays has that track and its instrument there too. One opened from
a clip has the clip, its scene, its track and its instrument. The
first tabs show the pattern's steps, by its [kind](#pattern-kinds), and the
page opens on the first of them. The last tab, Details, contains the pattern's
settings. `Tab` shows the next tab, `Shift+Tab` the one before, and a click on
a tab shows it.

| Setting on Details | What it does |
| --- | --- |
| Name | Renames the pattern, with `ENTER` |
| Size | The number of steps, from 1 to 4096 |
| Step size | How long a step is. By default it is the set's, on the [Set Defaults](MODEL.md#set-defaults) tab, shown with `(from set)`. |
| Time signature | The pattern's own time signature. By default it is the song's, shown with `(from song)`. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. While the pattern plays in the song's time signature, it is by default the song's, shown with `(from song)`. In a time signature of its own, it is by default the meter's usual grouping. |
| Entry size | How long a note placed on the roll is. By default it is the song's, shown with `(from song)`, else one step. |
| Step order | The order the steps play in. See [Play Directions](#play-directions). |
| Words | The lines a [Speech](synths/oscillators/SPEECH.md#words) instrument says, the next line each time the pattern plays, or the next word at each note under Note trigger. A new pattern says "test 1 2 3 4". Words cleared in their box say nothing, and `Bksp` on the field gives "test 1 2 3 4" back. Words stands in a column of its own, marked `* Speech synth only` under its box. `ENTER` opens the box to type in, and OK, `ESC` or `Tab` keeps the lines. |

Over the Roll and the Kit are the pattern's fields in two rows: Steps, Step size,
Kind and Step order over Time, Scale and Entry. They are the same settings
Details shows and edit the same way. `ENTER` or a click on Steps sets how many
steps the pattern has. Kind is shown only. Scale shows the scale the pattern
plays in, and is left out on a drum voice's or a kit's pattern. Down from the
lower row goes into the drawing, and Up from the drawing's top comes back, then
goes to the tabs and to the line over the page. The Roll has two more
fields after Entry, [Chords from](#chords-under-the-notes) and
[Compare with](#comparing-two-patterns).

The line under the fields shows which steps are in view when they do not
fit, such as `steps 1-12 ›`, and on the Kit which voices. The view follows
the cursor.

On the Roll and the Kit the cursor is a frame around its cell, which shows
inside a long note too. On the Kit, and in the boxes under the Roll, its whole
row and whole column are slightly lighter than the glass. On the Roll only the
name of its row and the number of its step are, so that the rows of a chord have
one shade from end to end.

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

The legend, shown by the square marked `L` at the page's lower right corner,
lists the keys that act where the cursor is, as it does on every page.

| Key | What it does |
| --- | --- |
| `Tab`, `Shift+Tab` | Show the next tab, or the one before |
| `M` | [Manipulates](#manipulate) the pattern |
| `O` | Loads another pattern of the same kind over this one |
| `L` | [Listens](#listen) to the pattern, or stops |
| `Home`, `End` | Go to the first or last step |
| `ESC` | Goes back |

## Pattern Kinds

A pattern is one of three kinds, and plays only on tracks of its kind. The
kind cannot be changed.

| Kind | What it plays | Its tabs |
| --- | --- | --- |
| Melodic | Notes and chords of a scale | [Roll](#piano-roll), Details |
| Drum voice | One drum, whose notes tune it | [Roll](#piano-roll), Details |
| Drum kit | All the drums of a kit | [Kit](#kit-grid), Details |

A pattern made from a clip is of its track's kind.

## Piano Roll

The Roll tab shows a melodic or a drum voice pattern on a piano roll. Each
column is a step, and each row is a note of the scale, or on a drum voice
pattern every note ([Drum Voice Patterns](#drum-voice-patterns)). `E3   3` is the E in octave 3, the
scale's third degree. The rows have the names the scale gives its notes, such
as `Bb` in F Major. The rows stand taller than lines of text, so that a
note reads as a bar. The rows that do not fit the window scroll as the
cursor moves. The line under the roll names the note under the cursor, such
as `Step 1: G1 in G Major, gate 1/8`, and the chord that sounds there, such as
`Step 22: Eb5 in G Major, in the chord Eb, gate 1/16`.

![The piano roll, on a bass pattern](screenshots/pattern_roll.png)

### Chords under the Notes

When you open a melody or a bass line from its clip, the Roll shows the chords
that play with it. In each bar, the rows of the chord's notes are shaded, in
every octave, so you can see which notes belong to the chord. The line Bar, over
the line Step, gives each bar its number, the chord's name and, where there is
room, its notes, such as `2  Eb  Eb G Bb`. Where the chord changes inside a bar,
the shading and the name change on that step. Where nothing sounds as a bar
starts and its first chord comes in a little later, as in an off-beat rhythm,
the name is at the start of the bar, and the shading changes where the chord is
played. A chord's note that is not in the scale has a row of its own.

Chords from chooses the track whose chords are shown, by its name and the clip's
scene, such as `chords (chorus)`. It starts on the first track of the scene that
plays chords, whether they are written in its pattern or made by its
[generators](GENERATORS.md). `ENTER` lists the scene's other tracks, with
`(none)` first. The choice changes only what you see, not what plays, and is
not saved in the set.

Chords from starts on `(none)`, and the line Bar over the steps has bar numbers
alone, where:

- no clip plays the pattern;
- the pattern is a drum's, or the chords' own;
- the clip's generators move its notes with the chords, so that the notes you
  hear are not the ones written.

### The Whole Pattern

Over the Roll, the whole pattern is drawn small, with its number of bars, its
bar lines, its chords' names and all of its notes. A frame shows the part you
see in the Roll. Click anywhere on it to see the steps there, or drag to scroll.
The cursor stays where it is, and the next key that moves it brings its step
back. While the pattern plays, a thin line crosses it. In a window too low for
an octave of rows under it, it is not drawn.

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
| Mouse wheel | Scrolls the rows, as the bar at their right does when you drag it or click on it. The cursor stays where it is, and the next key that moves it shows its row again. |
| `Space` or `ENTER` | Draws a note of the entry size and plays it once, or erases the one under the cursor. While the pattern is [listened to](#listen), the new note is heard on the next repeat. |
| `E` | Opens [Edit note](#edit-note) for the note under the cursor. On an empty step, it draws a note there first. |
| `I` | Inserts a step before the cursor |
| `D` | Removes the cursor's step |
| `[`, `]` | Shorten or lengthen the note under the cursor by a step. A note of one step is shortened to a half and then a quarter of it, never under 1/64. |
| `.` | Makes the note sharp, flat or natural |
| `X` | Splits the note at the cursor |
| `Bksp` | Erases the note |

The field Entry over the roll chooses how long new notes are.

| Mouse | What it does |
| --- | --- |
| Click on an empty cell | Draws a note of the entry size |
| Drag from an empty cell | Draws a note as long as the drag |
| Double click on a note | Opens [Edit note](#edit-note) for the note |
| Right click | Erases the note |
| Drag a note | Moves it to another step or pitch |
| Drag a note's right edge | Makes it, or its whole chord, longer or shorter, by the lengths of `[` and `]` |

One `Ctrl+Z` takes back every step of `[` and `]` you took on a note since the
cursor came to it.

### Drawing

Each note is a bar, darker the harder it plays. A note with no velocity of its
own is as dark as the song's Default velocity. A note shorter than a step fills
part of the cell. A note goes on for as long as it sounds, also where a later note starts
on another row before it ends. A later note on the same row ends it. Each note
of a chord ends on its own in the same way. A chord's hollow bar also ends the
bar before it on its row, though the earlier note sounds on.

Where notes overlap, `E` and a double click work on the note under the cursor.
`[`, `]` and `X` work on a chord from the row of its written note.

Over a note's right edge, the pointer turns into a left-and-right arrow, and
dragging there makes the note longer or shorter. The note can go past later
notes on other rows, and they all sound together. It stops where the next note
on its own row starts, at the pattern's last step, or, once it passes a later
note, at 4 whole notes. `]` stops at the same places. A chord lengthens whole,
as far as the last of its notes can go. A drag past the steps on screen goes on
a step at a time as the pointer moves, and the roll scrolls along with it.

While the pattern plays, a thin glowing line sweeps across the roll at the
moment playing. The line sweeps right to left where the pattern plays
backward. In a direction that chooses its steps as it plays, such as
brownian, the line jumps to each step played and sweeps it left to right.

Drawing a note inside a note held by [ties](#ties) splits the held note, whose
rest goes on after the new note. A long note with no ties ends where the new
note starts. Where another note has started between the two, the long note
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
| An arc under two bars | A [tie](#ties), with one bar a step |
| A curved line to the next note | A glide |
| Slanted cuts | A ratchet, one part a repeat |

If the pattern plays in more than one scale, the rows show degrees without
note names.

### Drum Voice Patterns

On a drum voice pattern, the Roll's rows are every note in every octave, such
as `C1`, `C#1` and `D1`, with no degrees. The kick's note is `C1`
([Octave Numbering](MODEL.md#octave-numbering)). A drum voice has no chords, so
[Edit note](#edit-note) has no part Chord there. Where the track's drum
rings out on its own whatever a note's length, as MechaDrum's does, each note
is drawn one step long. `[`, `]`, `X`, the Entry size field and dragging a
note's right edge are not offered, a drag from an empty cell moves the note it
draws, and the line under the roll gives no gate.

The Roll opens with `C1` as its lowest row and as much of octave 1 above it as
fits. The rows outside octave 1 are lightly shaded, and take notes as the
others do. A set with another [Drum octave](MODEL.md#set-defaults) opens and
shades its drums' rolls by that octave.

## Edit Note

Press `E` on a note, or double click it, for a window with all of the note's
settings. On an empty step, `E` puts a note there first, which stays when the
window closes.

![The window Edit note, on a note's chord](screenshots/note_window.png)

The parts of the settings are in a list down the left side. The window opens on
the part you last used.

| Part | Its settings |
| --- | --- |
| Chord | Chord, Inversion, Doubling, Borrowed scale, Omit, Bass, Bass Octave and the Tensions ([Chords](#chords)) |
| Velocity | Velocity and Accent ([Velocity](#velocity)) |
| Timing | Dot, Tie, Glide, Ratchet and Ratchet Offset ([Timing](#timing)) |
| Keyswitch | A switch for each slot of the instrument's Keyswitch Map ([Keyswitches](#keyswitches)) |
| CCs | CC 1 to CC 4 and Slide ([CCs](#ccs)) |
| Draws | How the note uses each draw that has numbers in it ([Draws](#draws)) |
| Advanced | Probability, Grab, and the clip's Grab track ([Advanced](#advanced)) |

A drum voice's note has no Chord. A kit's hit has only Velocity, Accent and
Probability.

| Key | What it does |
| --- | --- |
| Up, Down on the list | Show the part above or below |
| Right on the list | Goes into the part's settings. Left goes back to the list. |
| `Tab`, `Shift+Tab` | Show the next part, or the one before |
| `ESC` | Closes the window |

The settings take the same keys as those of any page. Each change is made at
once, and the pattern shows it. The X and a click outside the window also close
it, and the changes stay. Each `Ctrl+Z` takes back one change. Play and Stop
leave the window open, so you can change a note while you listen.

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

`I`, `D` and `E` do what they do on the roll. A click moves the cursor to the
cell clicked. A click on a row that is on or off also turns it, as `Space` does.
A click on a choice opens a list of its values right under the cell. On any
other row a double click does what `ENTER` does. A right click clears the value,
as `Bksp` does. One `Ctrl+Z` takes back every step of `[` and `]` you took on a
cell since the cursor came to it.

In the box Advanced of a pattern opened from a clip, the line Grab track is one
choice for the whole clip. `Space`, `ENTER` or a click opens the list of tracks,
`[` and `]` step through it, and `Bksp` chooses none.

## Kit Grid

The Kit tab shows a drum kit pattern as a grid of drum hits. Each row is a
drum, and each column is a step. Several drums can hit on one step. When the
drums do not fit, the line over the grid shows which are in view, such as
`voices 6-12 ▼`. Under the drums are the [lanes](#kit-lanes) of one of them,
always shown.

![The Kit tab of a drum kit pattern](screenshots/pattern_kit.png)

The rows are the voices of the track's
[MechaDrum kit](synths/oscillators/MECHADRUM.md#mechadrum-kit), with Cowbell
at the top. When the track plays FluidSynth or a MIDI device, they are the
drums of General MIDI, the lowest note at the bottom.

A hit fills its cell with a box, darker the harder it plays. A `>` in a circle
marks an accent, and a box of dots a hit that does not play every time. A hit
added by `Space` plays at the song's Default velocity until its own velocity is
set. Such a hit is as dark as that velocity, and its Velocity lane shows `?`.

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the drums and the lanes |
| `Space` or `ENTER` | Adds a hit at the Default velocity, or removes it |
| `[`, `]` | Make the hit softer or harder |
| `Bksp` | Removes the hit |
| `I` | Inserts a step before the cursor |
| `D` | Removes the cursor's step |
| `E` | Opens [Edit note](#edit-note) for the hit. Where there is no hit, it adds one first. |
| `PgUp`, `PgDn` | Move to the top drum, or to the [lanes](#kit-lanes) under the drums |
| Mouse wheel | Scrolls the drums, as the bar at their right does when you drag it or click on it. The cursor stays where it is, and the next key that moves it shows its row again. |
| `H` | Plays the drum under the cursor |

A click on a drum's cell does what `Space` does, a double click what `E` does,
and a right click what `Bksp` does. A click on Instrument in the line over the
page opens the kit.

One `Ctrl+Z` takes back every step of `[` and `]` you took on a hit since the
cursor came to it, on its drum or on a lane.

### Kit Lanes

The lanes under the grid show the hits of one drum, the one marked with `❯`.
It is the drum a hit was last put on, by a key or a click. Moving the cursor
over other drums does not change it.

| Lane | What it does | Keys |
| --- | --- | --- |
| Velocity | How hard the hit is, from 1 to 127; `?` is the song's Default velocity | `[`, `]`, `ENTER` to type |
| Accent | Adds the track's Accent to the velocity, and is a source of the [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) | `Space` or `ENTER` |
| Probability | How often the hit plays, in percent. Empty is always. | `[`, `]`, `ENTER` to type, `Bksp` for always |

On a step with no hit, `Space` or a click on the Velocity or Probability lane
adds a hit at the Default velocity, and a Velocity, an Accent or a Probability
set there adds one with it. A double click on a lane's number types it. `H` plays
the cursor's drum once, at the velocity of its hit on that step. A hit at the
Default velocity plays at the song's Default velocity.

## Listen

`L` plays the pattern over and over until `L` is pressed again. Play at the top
does the same on a pattern opened from the sidebar, and on one opened from a clip
it plays the clip. Stop stops either. The pattern goes on playing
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

It plays in the scale of the first clip that uses it, or in the song's. If the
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
| Splice | interleave (pattern) | Alternates with another pattern's steps: A w B x C y |
| Splice | splice (pattern, at cursor), splice after (pattern), splice before (pattern) | Adds another pattern's steps at the cursor, at the end or at the start |
| Splice | split into new patterns (N) | Makes new patterns of N steps each, such as `p1-split-1`. The original stays. |

## A Note's Settings

These are the settings of a note, by the parts of [Edit note](#edit-note). The
[boxes under the notes](#boxes-under-the-notes) have the same settings, a row
each.

### Velocity

| Setting | What it does |
| --- | --- |
| Velocity | How hard the note plays, from 1 to 127. With none of its own, it plays at the song's Default velocity, shown with `(from song)` in Edit note and as `?` in the box. `Bksp` gives that back. |
| Accent | Adds the track's Accent to the velocity ([Tracks](TRACKS.md)), and is a source of a built-in synth's [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) |

### Timing

| Setting | What it does |
| --- | --- |
| Dot | Makes the note's length dotted or a triplet, shown as `d` and `t` in the box |
| Tie | Joins the note to the next step. See [Ties](#ties). |
| Glide | Slides into the next note, on a synth with glide on. See [Glide and Probability](#glide-and-probability). |
| Ratchet | Repeats the note 1 to 16 times within the step |
| Ratchet Offset | Moves each repeat along the scale by this much, from -24 to 24. In a drum pattern it moves by semitones. |

### Ties

A tie holds a note through the next step. A sixteenth note followed by three
ties is a quarter note. In Edit note, Tie is a switch on the note. It ties the
next step to it, which must be empty, and turned off it takes away all of the
note's ties. In the box Timing, a tie is on the empty step itself, so that a note
can have several.

| When | What happens |
| --- | --- |
| A note has ties and a length of its own | The ties set its length |
| A tie follows a rest, or a note dropped by probability | It is silent |
| The pattern has a play direction | The tie holds the note that played just before it |
| The first step is a tie | It holds the last note of the previous repeat. It is silent the first time. |
| A tie follows a chord | It holds the whole chord |
| A tie follows a ratchet | It holds the last repeat |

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

Press `E` on a note, or double click it, and choose from the part Chord of
[Edit note](#edit-note). The chord's name and its notes on a keyboard are under
the settings.

| Setting | What it does |
| --- | --- |
| Chord | Builds a chord on the note. `(single note)` plays the note alone, and clears the chord's other settings. |
| Inversion | Which note is lowest. The first inversion moves the lowest note up an octave, the second moves two, and the third moves three in a chord of four notes or more. |
| Doubling | Plays notes again an octave away. See below. |
| Borrowed scale | Builds the chord from another scale. In C major, degree 6 with "Minor" and a triad from the scale is A flat major. |
| Omit | Leaves notes out. See below. |
| Bass | Plays a note under the chord. See below. |
| Bass Octave | Also plays the bass an octave lower |
| Tensions | Switches that add notes above the chord, such as `b9` |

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

Each slot of the map that is filled in has a switch in the part Keyswitch of
[Edit note](#edit-note), and a row in the box Keyswitch under the roll. A step
can have several slots on. With no slot filled in, there is no Keyswitch.

Where tracks with different instruments play the pattern, only the slots it uses
already are shown, by number. Open the pattern from a clip to see the slots of
that clip's track. A slot with no note in the map sends nothing.

### CCs

| Setting | What it does |
| --- | --- |
| CC 1 to CC 4 | Sends a value, from 0 to 127, at the start of the step. A dot sends nothing. |
| Slide | Moves smoothly to the next value, in place of jumping |

Each track chooses the CC number each row sends, on its
[MIDI CCs tab](TRACKS.md#midi-ccs). The label shows it, such as `CC 1 (74)`.
`(off)` sends nothing, and `(?)` means the tracks differ.

CC values also work on rests. Probability does not drop them, and ratchets do
not repeat them.

### Draws

[Draws](DRAWS.md) are lists of numbers that change notes and velocities each
time a step plays. The part Draws shows once a draw has numbers in it. See
[A Draw on a Step](DRAWS.md#a-draw-on-a-step).

### Advanced

| Setting | What it does |
| --- | --- |
| Probability | The chance that the step plays, from 0 to 100. The default is 100. See [Glide and Probability](#glide-and-probability). |
| Grab | Plays the note another track played most recently, in place of the step's own. It also works on an empty step. |
| Grab track | The track to grab from, for the whole clip. It is there for a pattern opened from a clip. See [Grabbing Notes](CLIPS.md#grabbing-notes). |

## Play Directions

Set Step order on the pattern's Details tab, or over its drawing.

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

A step order does not change how long the pattern lasts.

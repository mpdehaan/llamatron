# Patterns

A pattern is a sequence of steps, such as a bass line or a drum beat. Clips
play patterns, and many clips can play the same one.

## Patterns List

Click the sidebar's Patterns tag, or press `Ctrl+P`, to list the set's patterns. A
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
| `Bksp` | Deletes it. A pattern no clip plays goes at once. For a pattern clips play, a dialog asks first and says how many clips use it, such as `Used in 3 clips`. YES also takes the pattern out of those clips, and a clip left with no pattern is deleted. |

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
| `Bksp` | Deletes the group and every pattern in it, after asking. Where clips play them, the dialog warns how many, such as `Warning: patterns are used in 4 clips`, and YES also takes the patterns out of those clips. |

A pattern made on Arrange or on a clip's page goes in a group named after its
track. A drum pattern is made on Arrange, from a drum track's empty cell.

## Pattern Page

The line over the page names the pattern. A pattern opened from the sidebar that
only one track plays has that track and its instrument there too. One opened from
a clip has the clip, its scene, its track and its instrument. The
first tabs show the pattern's steps, by its [kind](#pattern-kinds), and the
page opens on the first of them. The next tab, Details, holds the pattern's
settings, and the last holds its [Fades](#fades). `Tab` shows the next tab,
`Shift+Tab` the one before, and a click on a tab shows it.

| Setting on Details | What it does |
| --- | --- |
| Name | Renames the pattern, with `ENTER` |
| Size | The number of steps, from 1 to 4096 |
| Step size | How long a step is. By default it is the set's, on the [Set tab](MODEL.md#set-tab), shown with `(from set)`. |
| Time signature | The pattern's own time signature. By default it is the song's, shown with `(from song)`. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. While the pattern plays in the song's time signature, it is by default the song's, shown with `(from song)`. In a time signature of its own, it is by default the meter's usual grouping. |
| Entry size | How long a note placed on the roll is. By default it is the song's, shown with `(from song)`, else one step. |
| Step direction | The order the steps play in. See [Play Directions](#play-directions). |
| Words | The lines a [Speech](synths/oscillators/SPEECH.md#words) instrument says, the next line each time the pattern plays, or the next word at each note under Note trigger. A new pattern says "test 1 2 3 4". Words cleared in their box say nothing, and `Bksp` on the field gives "test 1 2 3 4" back. Words stands in a column of its own, marked `* Speech synth only` under its box. `ENTER` opens the box to type in, and OK, `ESC` or `Tab` keeps the lines. |

Over the Roll, the Grid and the Kit stand the pattern's fields in two rows:
Steps, Step size, Kind and Direction over Time, Scale and Entry. They are
the same settings Details shows and edit the same way; Steps opens Size.
Kind is shown only. Scale shows the scale the pattern plays in, and is left
out on a drum voice's or a kit's pattern. Down from the lower row goes into
the drawing, and Up from the drawing's top comes back. The Roll has two more
fields after Entry, [Chords from](#chords-under-the-notes) and
[Compare with](#comparing-two-patterns).

The line under the fields shows which steps are in view when they do not
fit, such as `steps 1-12 ›`, and on the Kit which voices. The view follows
the cursor.

On the Roll, the Grid and the Kit the cursor is a frame around its cell, which
can be seen inside a long note too. On the Grid and the Kit its whole row and
whole column are slightly lighter than the glass. On the Roll only the name of
its row and the number of its step are, so that the rows of a chord have one
shade from end to end.

The Roll, the Grid and the Kit draw the lines between steps in four weights,
from the pattern's time signature and grouping at its step size. A double
line stands at the start and the end of a bar. A heavy line starts each
group of beats. A thin dark line starts each beat, and a light grey line
stands between any other two steps. The beat is the time signature's note
value, such as a quarter in 3/4 or an eighth in 6/8 and 7/8. The table
gives the lines with sixteenth-note steps.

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
| `S` | Sets the number of steps, from 1 to 4096 |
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
| Melodic | Notes and chords of a scale | [Roll](#piano-roll), [Grid](#grid), Details, [Fades](#fades) |
| Drum voice | One drum, whose notes tune it | [Roll](#piano-roll), [Grid](#grid), Details, [Fades](#fades) |
| Drum kit | All the drums of a kit | [Kit](#kit-grid), Details, [Fades](#fades) |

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
| `E` | Chooses how long new notes are |
| `[`, `]` | Shorten or lengthen the note under the cursor by a step |
| `H` | Opens the [Chord dialog](#chord-dialog) for the note |
| `.` | Makes the note sharp, flat or natural |
| `X` | Splits the note at the cursor |
| `Bksp` | Erases the note |
| `G` | Makes the note grab its pitch from another track ([Grabbing Notes](CLIPS.md#grabbing-notes)) |
| `K` | Chooses the note's [keyswitches](#keyswitches) |

| Mouse | What it does |
| --- | --- |
| Click on an empty cell | Draws a note of the entry size |
| Drag from an empty cell | Draws a note as long as the drag |
| Double click on a note | Opens the Chord dialog for the note |
| Right click | Erases the note |
| Drag a note | Moves it to another step or pitch |
| Drag a note's right edge | Makes it, or its whole chord, longer or shorter a step at a time, as `[` and `]` do |

One `Ctrl+Z` takes back every step of `[` and `]` you took on a note since the
cursor came to it.

### Drawing

A held note is one unbroken bar. A note shorter than a step fills part of the
cell. A note goes on for as long as it sounds, also where a later note starts
on another row before it ends. A later note on the same row ends it. Each note
of a chord ends on its own in the same way. A chord's hollow bar also ends the
bar before it on its row, though the earlier note sounds on.

Where notes overlap, `H`, `K` and a double click work on the note under the
cursor. `[`, `]` and `X` work on a chord from the row of its written note.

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
rest goes on after the new note. A note made long by its Gate ends where the
new note starts. Where another note has started between the two, the long note
sounds on under both. A new note takes away every note that starts on a step it
covers, on any row. Drawing on the step a chord starts on moves the chord to the
new row.

A note dragged onto a row outside the scale, such as `D#3`, becomes sharp or
flat, and dragged off it becomes natural again. The rows stay as they are until
you let the button go. A chord's note that has no row shows only then.

| Mark | Meaning |
| --- | --- |
| An outlined bar, lightly tinted | The other notes of a chord |
| A hollow bar | The written note of a chord that has an inversion. Its root plays an octave higher. |
| Lines down | The start of each step: heavy where a bar starts, thin where a beat starts, faint between |
| A heavy line across | The boundary between two octaves, under each octave's lowest note, over shaded rows too |
| A row such as `D#3` | A note outside the scale, a flat such as `Eb3` in a scale that has flats. The row shows only while a note uses it. |
| A bar marked `G` | A note that grabs its pitch |
| `◆` at the top | A step with keyswitches |
| Dim rows | Notes outside the track's octaves |

Set velocity, probability and other values on the [Grid](#grid). Insert and
remove steps there also.

If the pattern plays in more than one scale, the rows show degrees without
note names.

### Drum Voice Patterns

On a drum voice pattern, the Roll's rows are every note in every octave, such
as `C1`, `C#1` and `D1`, with no degrees. The kick's note is `C1`
([Octave Numbering](MODEL.md#octave-numbering)). A note drawn there writes
its letter, sharp or flat and octave in the step's Note row. A drum voice has no chords,
so `H` and the other notes of a chord are not offered. Where the track's drum
rings out on its own whatever a note's length, as MechaDrum's does, each note
is drawn one step long. `E`, `[`, `]`, `X`, the Entry size field and dragging a
note's right edge are not offered, a drag from an empty cell moves the note it
draws, and the line under the roll gives no gate.

The Roll opens with `C1` as its lowest row and as much of octave 1 above it as
fits. The rows outside octave 1 are lightly shaded, and take notes as the
others do. A set with another [Drum octave](MODEL.md#set-tab) opens and
shades its drums' rolls by that octave.

## Grid

The Grid tab shows the pattern as rows of values, one column a step. A drum
voice pattern has the [Roll](#piano-roll) as well as the Grid.

![The Grid of a bass pattern](screenshots/pattern_grid.png)

The Degree row is a gauge, with a bar rising to each note's degree, and the
note names at its left. A step with no degree or note is a rest. A light `/`
marks a value the step cannot have. Steps that start a beat have a bold
number.

| Key | What it does |
| --- | --- |
| Arrows | Move |
| `PgUp`, `PgDn` | Go to the previous or next section |
| `I` | Inserts a step before the cursor |
| `D` | Removes the cursor's step. On the Note row of a drum voice pattern, `D` types the note D, so move to another row first or click Remove step. |
| `Space` on Degree | Adds or removes a note |
| `ENTER` on Degree or Octave | Types the number |
| `A` to `G` on Note | Types the note |
| `Space` or `ENTER` on an empty step of Note | Writes a C, as typing `C` does |
| `Bksp` | Clears the value |

Type digits to enter a number. The other keys depend on the row. A row shows
`▣` when it is on.

| Row type | Keys |
| --- | --- |
| Number | Digits, `[`, `]`, `ENTER` to type, `Bksp` for the default |
| On or off | `Space` or `ENTER`, `Bksp` for off |
| Choice | `Space` or `ENTER` for the next, `[`, `]`, `Bksp` for none; on Inversion a digit, `0` for none |

A click moves the cursor to the cell clicked, wherever the cursor was. A click
on a row that is on or off turns it, as `Space` does. A click on a choice opens
a list of its values right under the cell, and a click on a value there
chooses it. On any other row a double click does what `ENTER` does, and a
statement's part with choices also opens its list under the cell. A right
click clears the value, as `Bksp` does.

A click at a height of the Degree gauge puts the step's note at that degree.
Dragging up and down from the click changes the degree as the pointer moves.
One `Ctrl+Z` takes back a whole drag, or every step of `[` and `]` you took on
a degree since the cursor came to it.

## Kit Grid

The Kit tab shows a drum kit pattern as a grid of drum hits. Each row is a
drum, and each column is a step. Several drums can hit on one step. When the
drums do not fit, the line over the grid shows which are in view, such as
`voices 6-12 ▼`.

![The Kit tab of a drum kit pattern](screenshots/pattern_kit.png)

The rows are the voices of the track's
[MechaDrum kit](synths/oscillators/MECHADRUM.md#mechadrum-kit), with Cowbell
at the top. When the track plays FluidSynth or a MIDI device, they are the
drums of General MIDI, the lowest note at the bottom.

A hit fills its cell with a box. A light box is a soft hit, a half-dark box a
medium hit, and a solid box a hard hit. A hit added by `Space` plays at the
track's Default velocity until its own velocity is set. Such a hit shows a
solid box, and its Velocity lane shows `?`.

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the drums and the lanes |
| `Space` or `ENTER` | Adds a hit at the Default velocity, or removes it |
| `[`, `]` | Make the hit softer or harder |
| `Bksp` | Removes the hit |
| `PgUp`, `PgDn` | Move to the top drum, or to the [lanes](#kit-lanes) under the drums |
| Mouse wheel | Scrolls the drums, as the bar at their right does when you drag it or click on it. The cursor stays where it is, and the next key that moves it shows its row again. |
| `H` | Plays the drum under the cursor |
| `I` | Opens the Instrument page of the track that plays the pattern, with the drum under the cursor chosen |

A click does what `Space` does, a double click what `ENTER` does, and a right
click what `Bksp` does.

One `Ctrl+Z` takes back every step of `[` and `]` you took on a hit since the
cursor came to it, on its drum or on a lane.

### Kit Lanes

The lanes under the grid show the hits of one drum, the one marked with `❯`.
It is the drum a hit was last put on, by a key or a click. Moving the cursor
over other drums does not change it.

| Lane | What it does | Keys |
| --- | --- | --- |
| Velocity | How hard the hit is, from 1 to 127; `?` is the track's Default velocity | `[`, `]`, `ENTER` to type |
| Accent | Adds the track's Accent to the velocity, and is a source of the [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) | `Space` or `ENTER` |
| Chance | How often the hit plays, in percent. Empty is always. | `[`, `]`, `ENTER` to type, `Bksp` for always |

On a step with no hit, `Space` or a click on the Velocity or Chance lane adds
a hit at the Default velocity, and a Velocity, an Accent or a Chance set there
adds one with it. `H` plays the cursor's drum once, at the velocity of its hit
on that step. A hit at the Default velocity plays at the track's Default
velocity.

## Fades

The Fades tab, after the tabs that show the steps, turns the pattern's sound up
or down as it plays, as a mixer's fader does. Fade In turns the pattern up from
its start. Fade Out turns it down up to its end.

![A pattern's Fades tab](screenshots/pattern_fades.png)

| Setting | What it does |
| --- | --- |
| Start | The level the fade starts at, from 0% to 200%. The default is 100%. |
| End | The level the fade reaches. The default is 100%. |
| Over | How long the fade takes, from 1/64 to 64 bars, set as a [tempo ramp's](SCENES.md#tempo-ramps) Over is. There is no fade until this is set. |
| Apply | `once` fades in over the first time the pattern plays in a clip, and fades out over the last. `each time` fades every time it plays. The default is `once`. |

In an example scenario, a clip plays patterns A, B and A. Pattern A has Fade
In set to `once`, so it fades in at the clip's start and not when it comes
back.

A pattern's fade multiplies with its scene's
[Fades](SCENES.md#fades), which also say where fades are heard. The line
under the tab's settings says that fades do not apply to MIDI exports or to MIDI
devices without an audio input.

## Listen

`L` plays the pattern over and over until `L` is pressed again. Play at the top
does the same on a pattern opened from the sidebar, and on one opened from a clip
it plays the clip. Stop stops either. The pattern goes on playing
through edits, and each edit is heard on the next repeat. Choosing another
pattern in the sidebar while it plays shows that pattern and plays it in
place of the first, from its first step. A double click on Stop puts the
cursor on the pattern's first step. On the piano roll the view also centers
on the note there, where the first step holds one.

While the pattern plays, the piano roll, the Grid and the Kit scroll with the
play head, so that it stays in sight, and the cursor stays on its step. Where
this scrolling leaves the cursor off screen, Left puts the cursor on the step the
play head is on, or on the first step once nothing plays. Right instead scrolls
the view back to the cursor. While the pattern goes on playing, the view then
follows
the play head again, so it scrolls away from the cursor once more.

| The pattern | What it plays through |
| --- | --- |
| Opened from a clip | That clip's track |
| Played by a track in the song | The first such track on Arrange, from the left |
| Not played by any track | The [Default Preview Instrument](MODEL.md#song-tab), which by default is the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind |

It plays in the scale of the first clip that uses it, or in the song's. If the
instrument cannot sound, the message above the page says why.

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
| Clear | clear conditions | Clears every Stop When, Restart When and Mute When |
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

## Rows and Sections

Below Degree and Octave, the Grid's rows are in sections. An open section's
heading is drawn `▾ Basics`, and a closed one's `▸ Basics`. `Space` or `ENTER`
on a heading opens or closes it. `PgUp` and `PgDn` move to the section before
and after, and scroll the page to its heading. By default, Basics and Timing are open.

| Section | Rows |
| --- | --- |
| Basics | #/b, Velocity, Accent |
| Chord | Chord, Tension, Scale, Inversion, Double, Omit, Bass, Bass Octave |
| Timing | Tie, Gate, Dot, Glide |
| Keyswitch | A row for each slot of the instrument's Keyswitch Map |
| Advanced | Probability, Ratchet, Ratchet Offset, Grab |
| CCs | CC 1 to CC 4, Slide |
| Use Draws | Rows for each draw that has numbers in it |
| Stop When, Restart When, Mute When | Conditions on each step |

### Basic and Timing Rows

| Row | What it does |
| --- | --- |
| Degree | The note, as a degree of the scale. 1 is the root. |
| Note (Drum patterns) | The note, as a letter from A to G |
| Octave | The note's octave |
| #/b | Raises or lowers the note a half step |
| Velocity | How hard the note plays, from 1 to 127. A blank velocity shows `?` and plays at the track's Default velocity, else the song's. `Bksp` blanks it. |
| Accent | Adds the track's Accent to the velocity ([Tracks](TRACKS.md)), and is a source of a built-in synth's [Mod Matrix](synths/MOD_MATRIX.md#accent-and-glide) |
| Tie | Holds the note before it through this step. See [Ties](#ties). |
| Gate | How long the note sounds, as a fraction of a whole note, such as 1/16, up to 4 whole notes. By default it is one step. |
| Dot | `d` makes the gate dotted and `t` makes it a triplet |
| Glide | Slides into the next note, on a synth with glide on |

A note rings past later steps if its gate is long, and stops when the same
pitch plays again, or at the end of the pattern.

A degree stays within the scale's range. To go higher or lower, change the
octave. If the pattern plays in more than one scale, the gauge shows numbers
in place of notes.

### Ties

A tie holds the note before it. A sixteenth note followed by three ties is a
quarter note. Ties can be put only on empty steps.

| When | What happens |
| --- | --- |
| A note has ties and a gate | The ties set its length |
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

Press `ENTER` on the Chord, Tension or Scale row to open the
[Chord dialog](#chord-dialog).

| Row | What it does |
| --- | --- |
| Chord | Builds a chord on the note |
| Tension | Adds notes above the chord, such as `b9` |
| Scale | Builds the chord from another scale. In C major, degree 6 with "Minor" and chord `3` is A flat major. |
| Inversion | Which note is lowest. `1` moves the lowest note up an octave, `2` moves two, and `3` moves three in a chord of four notes or more. |
| Double | Plays notes again an octave away. See below. |
| Omit | Leaves notes out. See below. |
| Bass | Plays a note under the chord. See below. |
| Bass Octave | Also plays the bass an octave lower |

**Named chords** are built from the note and ignore the scale. These are on C:

| Chord | What it builds | On C |
| --- | --- | --- |
| `M` | Major | C E G |
| `m` | Minor | C E♭ G |
| `sus2` | Sus2 | C D G |
| `sus4` | Sus4 | C F G |
| `dim` | Diminished | C E♭ G♭ |
| `aug` | Augmented | C E G♯ |
| `pow` | Power chord | C G |
| `M6` | Six chord | C E G A |
| `m6` | Minor six chord | C E♭ G A |
| `dom7` | Dominant seven | C E G B♭ |
| `M7` | Major seven | C E G B |
| `m7` | Minor seven | C E♭ G B♭ |
| `mM7` | Minor-major seven | C E♭ G B |
| `dim7` | Dim seven | C E♭ G♭ A |
| `m7b5` | Half-diminished | C E♭ G♭ B♭ |
| `aug7` | Augmented seven | C E G♯ B♭ |
| `augM7` | Augmented major seven | C E G♯ B |
| `7sus4` | Seven sus4 | C F G B♭ |
| `add9` | Add nine | C E G D |
| `madd9` | Minor add nine | C E♭ G D |
| `dom9` | Dominant nine | C E G B♭ D |
| `M9` | Major nine | C E G B D |
| `m9` | Minor nine | C E♭ G B♭ D |
| `dom11` | Dominant eleven | C E G B♭ D F |
| `M11` | Major eleven | C E G B D F |
| `m11` | Minor eleven | C E♭ G B♭ D F |
| `dom13` | Dominant thirteen | C E G B♭ D F A |
| `M13` | Major thirteen | C E G B D F A |
| `m13` | Minor thirteen | C E♭ G B♭ D F A |
| `+P8` | Octave | C, the C above |
| `+m3` | Minor 3rd | C E♭ |
| `+M3` | Major 3rd | C E |
| `+P4` | Perfect 4th | C F |
| `+m6` | Minor 6th | C A♭ |
| `+M6` | Major 6th | C A |

The last six are intervals of two notes. `+M6` is the interval, and `M6` is
the six chord.

**Scale chords** are plain numbers, built from every other note of the scale.
These are on degree 1 of C major:

| Chord | What it builds | On degree 1 of C major |
| --- | --- | --- |
| `5` | Root and fifth | C G |
| `3` | Triad | C E G |
| `7` | Seventh | C E G B |
| `9` | Ninth | C E G B D |
| `11` | Eleventh | C E G B D F |
| `13` | Thirteenth | C E G B D F A |

They change with the scale. In C major, `3` on degree 2 is D minor. In a scale
without seven notes, such as a pentatonic, they sound less like their names.

**Double** on C major, C4 E4 G4:

| Double | Plays |
| --- | --- |
| blank | C4 E4 G4 |
| `L+8` | C4 E4 G4 C5 |
| `A+8` | C4 E4 G4 C5 E5 G5 |
| `A-8` | C3 E3 G3 C4 E4 G4 |
| `T-8` | G3 C4 E4 G4 |

Double is applied after Inversion, and also works on a single note.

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

On the Grid, each slot has a row in the Keyswitch section, which `Space` or
`ENTER` turns on for a step. On the Roll, press `K` on a note for the
Keyswitch dialog, which lists the slots:

| Key | What it does |
| --- | --- |
| Up, Down | Move between slots |
| `Space`, or `0` to `9` | Turns a slot on or off |
| `ENTER`, or OK | Writes the slots to the step |
| `ESC`, or Cancel | Leaves the step as it was |

Slots show by number only, when tracks with different instruments play the
pattern. A slot with no note in the map sends nothing.

## Advanced

| Row | What it does |
| --- | --- |
| Probability | The chance that the step plays, from 0 to 100. The default is 100. |
| Ratchet | Repeats the note 1 to 16 times within the step |
| Ratchet Offset | Moves each repeat along the scale by this much, from -24 to 24. In a drum pattern it moves by semitones. |
| Grab | Plays the note another track played most recently. See [Grabbing Notes](CLIPS.md#grabbing-notes). |

## CCs

| Row | What it does |
| --- | --- |
| CC 1 to CC 4 | Sends a value, from 0 to 127, at the start of the step. A dot sends nothing. |
| Slide | Moves smoothly to the next value, in place of jumping |

Each track chooses the CC number each row sends, on its
[MIDI CCs tab](TRACKS.md#midi-ccs). The label shows it, such as `CC 1 (74)`.
`(off)` sends nothing, and `(?)` means the tracks differ.

CC values also work on rests. Probability does not drop them, and ratchets do
not repeat them. They become clip envelopes in a Live set.

## Use Draws

[Draws](DRAWS.md) are lists of numbers that change notes and velocities each
time a step plays. A draw's rows show here once it has numbers in it. See
[Use Draws](DRAWS.md#use-draws).

## Stop When, Restart When and Mute When

A step can test a draw to end the clip, restart the pattern or stay silent,
such as a fill every fourth bar.

Each condition is written down the step's column in five rows. See
[Statements About the Draws](DRAWS.md#statements-about-the-draws).

| Row | What it holds | Example: `AD % 4 = 3` |
| --- | --- | --- |
| c1 | A draw, or blank for no condition | `AD` |
| c2 | An operator: `<`, `<=`, `=`, `>=`, `>`, `odd`, `even`, `!=`, `+`, `-`, `%`, `*` or `/` | `%` |
| c3 | A number or a draw | `4` |
| c4 | How a result is compared | `=` |
| c5 | The number or draw it is compared with | `3` |

`ENTER` chooses a part from a list. `Bksp` removes the condition. A rest can
have one.

| Section | What happens when it is true |
| --- | --- |
| Stop When | The clip ends here, and its follow action takes over |
| Restart When | The pattern starts again, which counts as a repeat. The first step cannot have one. |
| Mute When | The step is silent |

If several are true, Stop When is used first, then Restart When, then Mute
When. They use the numbers taken on the same step.

An export gives up on a looping clip whose Stop When never comes true, after
9999 repeats.

In an example scenario, the draw AD has the slots 1, 2 and 3 and moves
forward, and the scene resets it. A 16-step pattern has Vel+=AD on step 8, a
rest, and Stop When `AD >= 3` on step 9. The clip plays the pattern twice,
then half of it, and ends.

## Play Directions

Set Step direction on the pattern's Details tab. A clip can use another direction
on its page.

| Direction | Order |
| --- | --- |
| forward | First step to last |
| reverse a | Step 1, then backward from the last |
| reverse b | Last step to first |
| alternate | Forward, then reverse |
| pendulum | Forward and back without repeating the ends |
| random | Any step |
| brownian | Forward half the time, back a quarter, and the same step a quarter |
| eitherway | Forward or back, equally often |

A direction does not change how long the pattern lasts.

## Chord Dialog

The Chord dialog, titled with the step and its pattern, chooses the step's
chord from lists. Open it with `ENTER` on
the Grid's Chord, Tension or Scale row, or on the Roll with `H` or a double
click on a note. On the Roll, `H` where there is no note puts one first. There
are lists for the chord, its inversion, its doubling, its tensions and the
scale it is borrowed from. The chord's name and notes show under the lists and
on the keyboard.

| Key | What it does |
| --- | --- |
| Arrows | Move within a list and between lists |
| `Tab` | Goes to the next list |
| `Space` on a tension | Turns it on or off |
| `Space` or `ENTER` on a group of scales | Opens its list of scales. `ENTER` borrows a scale, and `ESC` or Left closes the list. |
| `ENTER`, or OK | Writes the chord to the step |
| `ESC`, or Cancel | Puts the chord back as it was |

The pattern shows the chord as it is chosen.

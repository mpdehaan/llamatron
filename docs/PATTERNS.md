# Patterns

A pattern is a row of steps that clips play, written once and shared. This
page covers the Patterns page and the pattern editor, with its piano roll and
its rows.

![The Patterns page](screenshots/patterns.svg)

## Patterns Page

Patterns belong to the set, so every song can play them. `P` on the main
screen opens the Patterns page. The patterns are listed in a tab for each
group, the tabs and the patterns in each sorted by name. A group's tab ends
with a `+ (New)` row, which makes a pattern in the group. Patterns of a set
saved before groups existed are in an Ungrouped tab after the groups, and the
last tab, `+ New`, holds the `[ New Pattern Group ]` button. The list shows
each pattern's type, notes or drums, its number of steps, how long one play
lasts at the current song's tempo, and how many clips in every song use it.

`Tab` goes to the row of tabs and back into the list, as does Up from the
list's first row. Left and Right choose a tab on the row, and `PgUp` and
`PgDn` choose the tab before or after from anywhere.

| Key | What it does |
| --- | --- |
| `A` | Adds a pattern to the group and opens it. A new pattern is one bar in the current song's time signature at the set's step size: 16 steps in 4/4 at 1/16, 12 in 3/4 or 6/8, or 16 when a bar isn't a whole number of steps. |
| `ENTER` | Edits the selected pattern. |
| `N` | Renames the pattern, updating every clip that uses it. |
| `C` | Copies the pattern into its own group. |
| `G` | Moves the pattern to another group, picked from a list that ends with a new group. |
| `Bksp` | Deletes the pattern, once nothing uses it. |

On the row of tabs, the keys work on the chosen group:

| Key | What it does |
| --- | --- |
| `A` | Adds a pattern to the group. |
| `N` | Renames the group. |
| `C` | Copies the whole group under a new name. Each copied pattern's name starts with the new group's name. |
| `Bksp` | Takes every pattern out of the group, after asking. No pattern is deleted. |

A pattern made elsewhere, such as a blank pattern on Arrange, a new pattern on
the clip page or a MIDI import, goes in the group named after its track, and
renaming the track renames that group. The demos' patterns are grouped the
same way.

## Piano Roll

![The piano roll, on a bass pattern](screenshots/pattern_editor.svg)

A pattern that isn't a drum pattern opens on its piano roll. Each column is a
step, and each row is one note of the scale, highest at the top, labeled with
the note and octave in the File/Global page's octave labels and then the
degree, such as `E3   3`. A rule marks where each octave starts. When the
pattern plays under more than one scale, the rows show the octave and degree
alone, such as `oct3  3`, and the header says so.

### Drawing

A note is a bar that fills its cell. A held note is one unbroken bar through
the dividers, while two notes back to back keep the divider between them:
`█████│█████` is two notes and `███████████` one held note. A note shorter
than a step, from an entry size such as 1/32 on sixteenth steps or a short
gate typed on the rows, fills part of its cell, `███  `, as near as five
columns can show; a gate of a step and a half fills a cell and a half, so the
bar ends where the sound does.

A sharp or flat has a row of its own between its two degrees, labeled dim with
the note alone, such as `D#3`. The row appears while a note, or a chord's
note, of the pattern is on it, and disappears with the last one, so a pattern
in its scale shows only the scale, and the cursor reaches a pitch outside the
scale only where a note already has one.

A note that grabs its pitch from the clip's Grab track shows a `G` in reverse
video inside its bar, `▓▓G▓▓`, and nothing more: a chord on it has no thin
lines, and the line describing the step says `the grabbed note`, since what is
grabbed depends on the other track and isn't known until the song plays.

The cursor's cell stands between two double bars, `║▓▓▓▓▓║`, shaded on a note
and a reversed blank on an empty cell. Rows outside the octaves of the one
track that plays the pattern are dim and marked off with dots. The roll
scrolls up and down through the octaves to keep the cursor on screen, and
sideways as the rows do.

The two lines over the grid show the pattern's settings in aligned columns:
Steps, Step size, Drum and Direction, and under them Time, Scale and Entry,
the entry size, which is how long a note `Space` draws lasts; `(from song)`
marks a value taken from the song. The labels down the left take the same
width in both views, so the step columns stay in place when `Tab` switches.

### The Pencil

The roll is one pencil. `Space`, or `ENTER`, draws a note of the entry size at
the cursor, writing the note on its step and a tie on each further step it
covers, so the rows show exactly what was painted; only an entry size shorter
than a step writes a gate. `Space` on a note at the cursor's pitch, from any
of its cells, erases the note with every step it holds, as `Bksp` does, so
`Space` turns a note on and off. A note drawn again is a new note of the entry
size, and `Ctrl+Z` brings back an erased note.

A note drawn at another pitch inside a held note cuts the held note where the
new one starts, and the rest of the old note carries on after it as a note of
its own, so drawing never silences anything to the right. A note whose gate
reached over the new note's step ends where the new note starts, and a note
running past the end of the pattern is cut there. A note drawn on the step
where a chord starts moves the chord's root to that pitch, keeping the chord,
its tensions, scale, inversion and length; erasing the note removes the chord.

### Piano Roll Keys

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down a note of the scale, stopping at the edges. |
| `Home`, `End` | Go to the first and last step. |
| `Space`, `ENTER` | Draw a note of the entry size at the cursor, or erase the note under the cursor. |
| `H` | Picks the chord of the note under the cursor, from any of its cells, with `(none)` at the top to make it a single note again. On a step with no note, draws a note at the cursor first, as Space would. Where every clip that plays the pattern plays it under one scale, and the console has room, the picker draws a keyboard under its lists, the scale's keys outlined and the chord's filled. A chord's other notes are thin dim lines on their own rows, as long as the note, and follow the note rather than being edited on their own. |
| `[` (shrink), `]` (stretch) | Drag the end of the note under the cursor a step earlier or later, from any of its cells. A note shorter than a step becomes a whole step first, and the drag stops at one step and at the next note on the row. On a note whose length is a gate, stretching adds a tie after the gate's reach. |
| `K` | Picks the keyswitches of the note on the cursor's step, whichever row the cursor is on, in the dialog under Keyswitches below. A step no note covers takes none, and the status line says so. |
| `X` | The knife: splits the held note under the cursor at the cursor's step, the rest becoming a note of its own at the same pitch. |
| `.` | Cycles the note under the cursor through sharp, flat and natural. The note moves to the row that sounds it, between two degrees, and the cursor follows. |
| `Bksp` | Takes out the note under the cursor, with the steps it held. |
| `G` | Marks the note under the cursor to grab its pitch from the clip's Grab track, or unmarks it. |
| `E` | Picks the entry size: the song's, or a step size from 1/64 to a whole note. The entry size is the pattern's own setting; the Song page's Entry size is what a pattern starts with. |
| `Tab` | Switches to the rows, and back. The pattern editor opens in the view it was left in. |

The legend keeps to drawing; `X` and `G` work but are listed only in `F1`.
`S` and `R`, which work on the whole pattern (Editor Keys, below), work on the
roll too. Steps are inserted and removed in the rows view.

Velocity, probability and the other values, dotted and triplet gates among
them, are set on the rows; the roll draws the bar of what sounds. A chord can
be picked in either view: `H` on the roll and `ENTER` on the Chord row open
the same [Chord Selector](#chord-selector). The roll shows a named chord's
other notes where they sound in the pattern's scale, so C minor in C major
shows its E♭ on a dim `D#3` row between D and E; it shows none when the
pattern plays under more than one scale. A scale chord's notes are degrees and
always show. A chord with an inversion plays its root an octave up, so the
note is drawn hollow (`░░░░░`) where it is written, with a thin line where the
root sounds. Drum patterns have no roll, and open on their rows.

## Rows View

![The pattern editor's rows, on a bass
pattern](screenshots/pattern_editor_rows.svg)

Each column is a step, and each row is one kind of value. The grid is as wide
as the pattern's step count; a pattern wider than the screen scrolls sideways
with the cursor, `steps 1-11 ›` at the right of the header saying which steps
are shown. Typing never moves the cursor or grows the grid; the arrows move,
stopping at the edges.

### Degree Gauge

Degree is a gauge: a bar in each step's column rising to the note's degree,
one row per note of the scale, labeled with the scale's notes down the left,
and the degree as a number under the bars, where the cursor sits. The
header's second line names the scale the gauge is drawn in: the scale the
pattern plays under, or the song's when no clip plays it. When the pattern
plays under more than one scale, the rows are numbered instead, and the header
says so. Octave sits under the gauge. Degree and Octave stay at the top while
the rows beneath scroll on a short screen; on a taller terminal nothing
scrolls.

### Typing Numbers

Digits build up a number in a cell, so `1` then `2` makes 12. A new number
starts once the cursor moves, or when the next digit would go out of range.

### Steps, Rests and Beats

A step with no degree or note is a rest. Rows only a note can hold, such as
Octave, Velocity and Chord, show a light `/` on an empty step, and their keys
leave the legend there. Rows a rest can hold, Tie, CC 1 to 4, Slide, the Use
Draws rows and the statements, stay open; Tie shows `/` on a step with a note,
which can't take a tie.

Every step lasts the pattern's step size, shown at the top with the number of
steps. The header's second line shows the time signature the pattern is drawn
in, the song's unless the pattern sets its own through `R` (Reconfigure). A
step that starts a beat has a bold number and a double line down its left
edge, so a 16-step pattern in 4/4 is marked at 1, 5, 9 and 13, and in 6/8 at
1, 7 and 13; this changes only the drawing. A note sounds for its gate, which
can run past later steps but stops at the end of the pattern. A new note gets
the song's default octave and a blank gate, one step long.

## Editor Keys

These keys work throughout the rows view:

| Key | What it does |
| --- | --- |
| `ESC` | Goes back. |
| Arrows | Move. |
| `Home`, `End` | Go to the first and last step. |
| `PgUp`, `PgDn` | Jump to the previous or next section heading under Octave, stopping at the first and the last. |
| `Tab` | Switches to the piano roll. |
| `I` | Inserts an empty step before the cursor's step. |
| `D` | Removes the cursor's step, while there is more than one. |
| `S` | Sizes the pattern: 1 to 4096 steps. Asks first if steps with something in them would be cut. |
| `R` | Reconfigures the pattern, from the list below. |
| `L` | Listen: plays the pattern at once, over and over, until `L` is pressed again; the status line says the scale. The pattern plays in its own direction, in the scale of the first clip that uses it or else the song's, through the song's Preview instrument, set on the [Song page](OBJECT_MODEL.md). With no Preview instrument it plays General MIDI's piano through [FluidSynth](FLUIDSYNTH.md); a drum pattern always plays General MIDI's drum kit. Where neither can sound, `L` is not offered. Listen never stops a song playing from Arrange, and an edit is heard at the next pass. Leaving the page stops it, as does playing from Arrange, so the song is heard alone. While the pattern plays, in Listen or in a clip of a song playing from Arrange, the piano roll shows a read head, a thin light yellow line on the sounding step, and the rows show that step's number in light yellow; a direction that chooses its steps as it goes shows neither. `L` on the Patterns page does the same for the selected pattern. |
| `Space` | On the Degree row, takes the note off the cursor's step, or puts the scale's first degree on an empty step. |
| `Bksp` | Clears the cursor's step, on the Degree row. |
| `[`, `]` | Adjust the value at the cursor down and up, on every row that holds a number; `-`, `+` and `=` do the same. |

## Reconfigure

`R` (Reconfigure) opens a list of changes to the whole pattern, which keeps
the legend short:

| Choice | What it does |
| --- | --- |
| `load over` | Load a copy of another pattern over this one, asking first if this one has notes |
| `step size` | The pattern's own step size, a whole number or a fraction such as 1/8. Blank uses the song's. |
| `time signature` | The pattern's own time signature, such as 3/4, for a pattern in another meter than the song. Blank uses the song's. It changes which steps are marked as beats, and the grid of the pattern's clips in Live. |
| `drum on` or `drum off` | Notes and drums use different values, so changing between them clears the notes, and always asks first. |
| `direction` | The play direction |
| `rename` | Rename the pattern |

### Munge

`M` (Munge) lists ways to change the whole pattern at once, under eight
headings that open and close. `Space` or `ENTER` on a heading opens it, `PgUp`
and `PgDn` jump between headings, and open headings stay open next time.
Typing searches every choice under every heading. A choice ending in
`(cursor)` works around the cursor's step, `(N)` asks for a number, and
`(pattern)` asks for another pattern. Every choice is one undo step. In the
examples, the steps are A B C D E F G H and the cursor is on C.

| Heading | Choice | What it does |
| --- | --- | --- |
| Clear | clear all except pitch | Blank everything but which notes play: Degree, Octave, #/b and the chord rows stay, and every note becomes one step long |
| Clear | clear conditions | Blank every step's Stop When, Restart When and Mute When |
| Clear | clear chords | Blank every chord, with its tension, scale and inversion, leaving the note it was built on |
| Clear | clear every Nth step (N) | Make a rest of every Nth step, to thin a busy line: with 4, the 4th, the 8th and so on |
| Clear | crop (cursor) | Remove every step after the cursor's step |
| Copy | copy after to end (cursor) | A B C D E F G H C D E F G H |
| Copy | copy after to start (cursor) | C D E F G H A B C D E F G H |
| Copy | copy before to end (cursor) | A B C D E F G H A B C |
| Copy | copy before to start (cursor) | A B C A B C D E F G H |
| Copy | mirror | Add the steps again, backwards: A B C D becomes A B C D D C B A |
| Other Patterns | interleave (pattern) | Put one step of the other pattern after each step of this one, which becomes twice as long: A w B x C y and so on. The other pattern is read round and round, and not changed |
| Other Patterns | splice after (pattern), splice before (pattern), splice (pattern, cursor) | Add a copy of the other pattern's steps after this one's last step, before its first, or before the cursor's step |
| Other Patterns | split into new patterns (N) | Make new patterns of this one's steps, N each, 16 to start: 64 steps called `p1` give `p1-split-1` to `p1-split-4`. The pattern itself is unchanged, and a dialog names the patterns made |
| Pitch | apply voice leading (no octave shift) | Give every chord after the first the inversion that moves its notes least from the chord before, as a keyboard player keeps the hand in one place. The first chord stays as written |
| Pitch | apply voice leading (octave shift) | The same, and a chord may also move an octave down or up where that is nearer still |
| Pitch | invert melody (cursor) | Mirror every note around the cursor's note: a note 2 scale steps above it ends 2 below, so a rising line falls |
| Pitch | randomize pitches | Shuffle which pitch each note plays; the rhythm stays |
| Pitch | reverse pitches | The pitches play in backwards order on the same rhythm |
| Reorder | pivot (cursor) | Swap what's before the cursor with what's after it |
| Reorder | randomize all | Shuffle the steps into a random order. The shuffle is an ordinary edit, not seeded, so every randomize differs |
| Reorder | randomize after (cursor), randomize before (cursor) | Shuffle the cursor's step and the steps after it, or before it, among themselves |
| Reorder | reverse all | Reverse the whole pattern |
| Reorder | reverse after (cursor), reverse before (cursor) | Reverse every step after the cursor, or before it |
| Rhythm | divide long notes | A note lasting several steps, by ties or a long gate, becomes a note on every step it covered |
| Rhythm | join repeated notes | Neighboring steps at the same pitch become one long note: the first keeps the note and the rest become ties |
| Rhythm | randomize rhythm | Move the notes earlier and later among the rests, keeping their order and lengths |
| Roll | roll left (cursor), roll right (cursor) | Turn one side of the cursor by one step: roll left turns the cursor's step and those before it, A B C becoming B C A; roll right turns the cursor's step and those after it, C D E F G H becoming H C D E F G |
| Roll | roll left (N), roll right (N) | Turn the whole pattern N steps, a step pushed off one end coming in at the other: A B C D E F G H rolled left 3 gives D E F G H A B C |
| Velocity and CCs | humanize velocity (N) | Move each typed velocity up or down at random by at most N |
| Velocity and CCs | smooth CCs | Fill the blanks between two values on each of CC 1 to CC 4: 20, blank, blank, blank, 100 becomes 20, 40, 60, 80, 100. The Slide row makes a finer sweep as the pattern plays; smooth CCs writes values that can be seen and changed |
| Velocity and CCs | smooth velocity | The same on Velocity, on the steps that hold a note |

A choice that would make the pattern longer than a pattern may be is refused,
and a drum pattern is never combined with a pattern of notes. After a reverse,
a pivot or a roll the cursor stays on its step; after steps are added in
front, it stays on its note.

Choosing the same reverse or pivot again undoes it. On a drum pattern's Note
row, `D` types the note D, so move to another row to remove a step.

## Rows and Sections

Under Degree and Octave, the rows come in sections that open and close like an
accordion. Each section is headed by a row with a rule above and below and no
step dividers, labeled `+` and the section's name while closed, such as
`+ Advanced`, and `-` and the name while open. The cursor moves onto a heading
like any row, keeping its step, and the name shows in reverse video; `Space`
or `ENTER` opens or closes the section, and `PgDn` and `PgUp` jump between
headings.

Basics and Timing start open, and the editor remembers which sections are open
for every pattern while it runs. Rows that don't fit the screen scroll to keep
the cursor's row in view. The sections, in the order a step works them out:

- **Basics:** #/b, Velocity, Accent;
- **Chord:** Chord, Tension, Scale, Inversion, Double, Omit, Bass, Bass Octave;
- **Timing:** Tie, Gate, Dot, Glide;
- **Keyswitch:** a row for each slot of the instrument's Keyswitch Map, shown
  only once the instrument has a Keyswitch Map or a step uses a slot;
- **Advanced:** Probability, Ratchet, Ratchet Offset, Grab;
- **CCs:** CC 1 to CC 4, Slide;
- **Use Draws:** the rows that use the draws, shown only for the draws that
  hold a value in the current song;
- **Stop When, Restart When, Mute When:** a statement about the draws on each
  step, which stops the clip, starts the pattern over or mutes the step.

### Basic and Timing Rows

| Row | Values | Keys |
| --- | --- | --- |
| Degree | The gauge, 1 up to the size of the scale, where 1 is the root | Digits, `[` `]`, `Bksp` empties the step |
| Note (drum patterns) | A to G, with no gauge | Letters, `Bksp` empties the step |
| Octave | -2 to 8 with Live's labels, 0 to 10 with llamatron's (Octave labels on the File/Global page) | Digits, `[` `]`, `Bksp` sets the default |
| Tie | `●` on an empty step after a note holds the note through that step. See Ties below. | `Space` or `ENTER` toggles, `Bksp` turns it off. Only on empty steps. |
| Gate | How long the note sounds, in whole notes, such as 1/16 or 5/16. Blank is one step. | `[` `]` step through 1/64, 1/32, 1/16, 1/8, 1/4, 1/2, 1, 2 and 4, `ENTER` types a whole number or a fraction, `Bksp` makes it one step. |
| Dot | `d` makes the gate dotted, half as long again, and `t` a triplet, two thirds as long, so 1/16 with `d` is 3/32 | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| #/b | Sharp or flat: moves the note a half step up or down | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Chord | Builds a chord on the note | `ENTER` chooses from the list, `Space` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Inversion | Which of the chord's notes is at the bottom: blank for root position, `1` moves the lowest note up an octave, `2` the lowest two and `3` the lowest three, which only a chord of four notes or more has, so a triad plays `3` as `2`. A step with no chord shows `/`, and the piano roll draws the chord's other notes where the inversion plays them. | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Double | Plays notes of the step's chord, or its one note, again an octave away, after the Inversion: `L+8` the lowest note an octave up, `A+8` every note an octave up, `A-8` every note an octave down, `T-8` the top note an octave down. See Doubling below. | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Omit | Leaves the chord's own notes out by role, after its tensions and before its Inversion: `no3` the 3rd, `no5` the 5th (a shell), `no1` the root (rootless), `no35` the 3rd and 5th (root and 7th), `no15` the root and 5th (the guide tones, 3rd and 7th). A tension is never left out. See Leaving Notes Out below. | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Bass | A note under the chord, a slash chord's bass, as the scale step from the chord's root with a flat or a sharp: `3` is C/E on C, `b7` is C/B♭, `2` on F is F/G. It plays once, in the nearest octave below the chord's lowest note, and moves with the chord and the key. See Slash Chords below. | `Space` or `ENTER` goes to the next, `[` (dec) and `]` (inc) step back and forward, `Bksp` clears |
| Bass Octave | `●` plays the Bass's octave below it too, as stride and gospel pianists play the bass. Blank is off. | `Space` or `ENTER` toggles, `Bksp` turns it off |
| Velocity | 1 to 127. A blank step plays at the Default velocity of the track that plays the pattern, 127 unless the track or its instrument says otherwise. | Digits, `[` `]`, `ENTER` to type, `Bksp` sets the default |
| Accent | `●` adds the Accent of the track that plays the pattern to the step's velocity, typed or default, stopping at 127. Blank is off. See [Tracks](TRACKS.md). | `Space` or `ENTER` toggles, `Bksp` turns it off |
| Glide | `●` makes the note run slightly into the next one, which a synth with glide on slides across. Blank is off. | `Space` or `ENTER` toggles, `Bksp` turns it off |
| Keyswitch section, a row for each slot | Whether the step's note is played with that slot of the instrument's Keyswitch Map. See Keyswitches below. | `Space` or `ENTER` toggles, `Bksp` clears |

When the scale is known, the Degree gauge is as tall as the scale, five rows
for a pentatonic scale and seven for a major one, and a degree can't go past
it: `]` at the top and `[` at the bottom stay put, and the status line says
`top of C_major: change the octave on the Octave row`, since the gauge and the
Octave row together make the note. A file can hold a degree past the scale's
top, such as 9 in a seven-note scale; the editor shows and plays it as degree
2 an octave higher, and writes it back within the scale when nudged. When the
scale isn't known, the gauge has seven numbered rows, any degree up to the
largest scale the pattern plays in can be typed, and a degree above the rows
fills the gauge and marks its number with `▲`.

### Ties

Tie draws a note out across the steps after it: put a note on a step, press
`Space` on the empty steps that follow, and the note sounds through every
tied step. A sixteenth note followed by three ties is a quarter note, one bar
on the piano roll.

Ties win over the gate: a note with ties after it sounds to the end of its
ties whatever its gate says, and the line under the grid says when a gate is
overridden. A note with no ties keeps its gate, so lengths can be drawn with
ties or typed as gates. The Tie row works only on empty steps, since a tied
step plays nothing of its own; typing a degree on a tied step removes the tie,
so the note ends there and later ties hold the new note. Emptying a note with
`Bksp` clears the ties after it too. In detail:

- A tie after an empty step, or after a note that probability dropped, is
  silent.
- Ties go in the order the steps play, so with a play direction a tie holds
  whichever note played just before it.
- A tie on a pattern's first step holds the last note of the pass before,
  across repeats and loops of the same clip, which a gate can't do, since
  gates stop at the end of the pattern. At the very start of a clip, a new
  scene's included, the tie is silent.
- A tie holds a whole chord, or the last slice of a ratchet, and glide on the
  note acts at the end of the held note.
- A tied step can still send CC values and take draws, like any empty step.
  During a morph, a tie on the first step follows the clip's own pattern.

### Glide and Probability

Glide does nothing before a rest or the same pitch. Probability, on the
Advanced rows, is rolled each time the song plays or exports, once for each
repeat and each ratchet slice. A dropped note is silent however long its gate,
and the note after it plays as normal. Each play rolls afresh, as does a scene
or clip launched again while the song plays, and a looping clip each time
round; an edit made while the song plays keeps what was already rolled.

### Chords

The Chord section holds everything about a step's chord. `ENTER` on the Chord,
Tension or Scale row opens the [Chord Selector](#chord-selector), and on those
three rows `[`, `]` and `Space` step through the choices, stopping at the
first and the last; the Scale row steps through every scale type in the Chord
Selector's order. While the cursor rests on a step with a chord, the status
line names the chord and its notes.

A step whose Scale is set takes its degree and scale chord from that scale
type on the clip's root, which is how a chord is borrowed: in C major, degree
6 with the Scale "Minor" and the chord `3` plays A flat major. A tension is
added above the chord's root, so `dom7` on degree 5 with `b9` and `13` plays G
B D F A♭ E. A single note takes no tensions.

There are two kinds of chord.

**Named chords** are built in exact half steps up from the note, ignoring the
scale, so they can play notes outside it: in C major, `M` on degree 3 is E
major, with G#. The notes shown are on C:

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

The last six are **intervals**, two notes each, for a line in octaves, 3rds or
6ths, as a pianist doubles a melody. The `+` keeps `+M6`, the major 6th alone,
apart from `M6`, the six chord. A chord progression's chords leave them out.

**Doubling.** The Double row plays notes again an octave away, after the
Inversion, so octaves under a melody or a chord with its root on top take one
step. A note already playing isn't added twice. On C major, C4 E4 G4:

| Double | Plays |
| --- | --- |
| blank | C4 E4 G4 |
| `L+8` | C4 E4 G4 C5 |
| `A+8` | C4 E4 G4 C5 E5 G5 |
| `A-8` | C3 E3 G3 C4 E4 G4 |
| `T-8` | G3 C4 E4 G4 |

With Inversion 1 the chord plays E4 G4 C5, so `L+8` plays E4 G4 C5 E5. A
single note doubles too: degree 1 with `A+8` plays C4 and C5.

**Leaving notes out.** A pianist often plays a seventh chord with three
fingers. On C7, C4 E4 G4 B♭4:

| Omit | Plays | Called |
| --- | --- | --- |
| `no3` | C4 G4 B♭4 | C7(no3) |
| `no5` | C4 E4 B♭4 | a shell |
| `no1` | E4 G4 B♭4 | rootless |
| `no35` | C4 B♭4 | root and 7th |
| `no15` | E4 B♭4 | the guide tones |

**Slash chords.** The Bass row plays a note under the chord, as a chart
writes F/G or C/E. On C major in C major, C3 E3 G3:

| Bass | Plays | Chart |
| --- | --- | --- |
| `7` | B2 C3 E3 G3 | C/B |
| `b7` | B♭2 C3 E3 G3 | C/B♭ |
| `5` | G2 C3 E3 G3 | C/G |
| `3` | E2 C3 E3 G3 | C/E |
| `3` with Bass Octave | E1 E2 C3 E3 G3 | C/E, the bass in octaves |

The Inversion still shapes the chord above the bass: C/E with Inversion 2
plays E2 G3 C4 E4.

**Scale chords** are the plain numbers. They stack every other note of the
scale, so they use only its notes; the scale decides whether each is major,
minor or diminished, and they change with it. On degree 1 of C major:

| Chord | What it builds | On degree 1 of C major |
| --- | --- | --- |
| `5` | Root and fifth | C G |
| `3` | Triad | C E G |
| `7` | Seventh | C E G B |
| `9` | Ninth | C E G B D |
| `11` | Eleventh | C E G B D F |
| `13` | Thirteenth | C E G B D F A |

In C major, `3` on degree 2 is D minor, and `5` on degree 7 is B and F, a
diminished fifth. A `13` uses every note of a seven-note scale. In pentatonic,
blues and other scales without seven notes, every other note isn't a third, so
scale chords sound less like their names. A plain number always means a scale
chord, which is why the named dominant chords are `dom7` to `dom13`.

Drum patterns have no Chord row.

### Keyswitches

A step can name keyswitches, the notes that change how a plugin plays, from
the ten slots of its instrument's Keyswitch Map
([Instruments](INSTRUMENTS.md)). In the rows, the Keyswitch section has a row
for each slot the map gives a name or a note, labeled with the slot's name,
and each step's cell is a toggle: `Space` or `ENTER` turns the slot on for the
step's note, `Bksp` turns it off. A step may have several slots on. The rows
are the instrument's when the instrument is known for certain, as described
below; otherwise the section has a row, labeled by number, for each slot a
step already uses, and the line over the rows says why. A pattern with no
Keyswitch Map for its instrument and no step using a slot has no Keyswitch
section: set up the map on the Instruments page, or use `K` on the piano roll,
and it appears.

On the piano roll, `K` opens a dialog of the ten slots, numbered 0 to 9:

| Key | What it does |
| --- | --- |
| Up, Down | Move through the slots. |
| `Space` | Turns the slot under the cursor on or off. |
| `0` to `9` | Turn that slot on or off, wherever the cursor is. |
| `ENTER` | OK: the step takes the slots that are on. |
| `ESC` | CANCEL: nothing changes. |

The dialog shows each slot's name and note when the instrument is known for
certain: the pattern editor was opened from a clip, whose track plays the
instrument, or every track that plays the pattern uses the one instrument.
Otherwise it shows the slots by number and says why, since a pattern stores
slot numbers and is shared by every clip that plays it. A slot with no note in
the map can be turned on, and plays nothing until the instrument gives it a
note.

On the piano roll, a step whose note has keyswitches shows a magenta `◆` in
the roll's top row, in the step's column, over a note's bar when there is one.
The line under the grid names the cursor's step's keyswitches in both views.

## Advanced

![The pattern editor on the advanced
rows](screenshots/pattern_editor_advanced.svg)

`PgDn` to the `Advanced` heading and `Space` opens these rows.

| Row | Values | What it does |
| --- | --- | --- |
| Probability | Chance of playing, 0 to 100, default 100 | Digits, `[` `]`, `ENTER` to type, `Bksp` sets the default |
| Ratchet | 1 to 16 | Splits the step into that many equal notes in the same time |
| Ratchet Offset | -24 to 24 | Moves each ratchet note that much further along the scale than the last. In a drum pattern it moves by half steps. |
| Grab | `●` or blank | Plays the note the clip's Grab track most recently played instead of the step's own, or the root of a chord, however inverted or voiced. A chord on the step's Chord row is built on the grabbed note. On an empty step, marking gives it the root in the default octave as a note of its own, with a velocity and a gate like any other, and a marked step can't hold a chord. |

Gate and Dot are in Timing, with Tie, because ties draw a note's length where
it shows, and most patterns need nothing else. Unset values show a dot. The
number rows take digits, `[` (dec) and `]` (inc), or `ENTER` to type, and
`Bksp` sets them back. Grab is toggled with `Space`.

Grab works like a step sequencer's note grab, taking notes from the track each
clip names in Grab track; [Clips](CLIPS.md) explains it.

## CCs

![The pattern editor on the CC rows](screenshots/pattern_editor_cc.svg)

The CC rows send MIDI CC values, like a step sequencer's aux rows. Each track
decides which CC number each row sends, so one pattern can move different
controls on different tracks.

| Row | Values | What it does |
| --- | --- | --- |
| CC 1 to CC 4 | 0 to 127 | Sends that value at the start of the step. A dot sends nothing, so the last value holds. The label says which CC number the row sends on the tracks that play the pattern, such as `CC 1 (74)`, `(off)` when it sends nothing there, or `(?)` when the tracks differ; a pattern no track plays shows the plain `CC 1`. |
| Slide | `●` or blank | Ramps each of the step's CC values to that row's next value instead of jumping, like slide on a groovebox |

CC rows and Slide can be set on a rest, so a sweep carries on through silence.
The number rows take digits, `[` (dec) and `]` (inc), or `ENTER` to type, and
`Bksp` clears them. A ratchet doesn't repeat the values, and probability
doesn't drop them.

In a Live set, each CC becomes a clip envelope, and Live draws a slide as a
straight line. In MIDI files, a slide is sent as a new value every 1/64 note.

## Use Draws

The song has eight draws, AD to HD: short lists of numbers the whole song
shares, set on the [Draws](DRAWS.md) page. Each time a step uses a draw it
adds the draw's next number to its note or velocity, so one pattern can play
differently on every pass, or climb a little each time a riff comes round.

The `Use Draws` section has three rows for each draw that holds a value in the
current song, and is absent while every draw is empty:

| Row | Values | What it does |
| --- | --- | --- |
| Note+=AD | `+`, `-` or blank | `+` moves the note up the scale by the draw's next value and `-` down; blank leaves it. Not in drum patterns. |
| Vel+=AD | `+`, `-` or blank | `+` adds the draw's next value to the velocity and `-` takes it off, keeping it between 1 and 127. |
| Reset AD | `●` or blank | Sends the draw back to its first slot before the step draws. |

`Space` or `ENTER` cycles `+`, `-` and blank, `[` (dec) and `]` (inc) step
back and forward, and `Bksp` clears. Every row can be set on an empty step,
and erasing a note leaves its Use Draws rows alone. A step draws from a draw
once, however many of its rows use it, and draws whether its note sounds or
not. [Draws](DRAWS.md#use-draws) says more.

## Stop When, Restart When and Mute When

A drummer who plays the fill only every fourth bar, a riff that stumbles and
starts again, a phrase that breaks off in its third time: each is a player
deciding at one moment by a count kept in the head. These sections give every
step that decision, with a draw as the count.

Each section holds one statement about the draws on each step, written down
the step's column in five rows, `c1` to `c5`: the five parts of a
[statement about the draws](DRAWS.md#statements-about-the-draws), stood on
end.

| Row | Holds | Example: `AD % 4 = 3` |
| --- | --- | --- |
| c1 | The draw, or blank for no statement | `AD` |
| c2 | The operator: `<`, `<=`, `=`, `>=`, `>`, `odd`, `even`, `!=`, `+`, `-`, `%`, `*` or `/` | `%` |
| c3 | A number or a draw | `4` |
| c4 | After a sum, how the result is compared | `=` |
| c5 | After a sum, the number or the draw the result is compared with | `3` |

`AD >= 3` takes the first three rows and `AD odd` the first two; rows a
statement doesn't use show a light `/`. `ENTER` chooses a part from a list,
`Space` goes to the next choice or number, `[` (dec) and `]` (inc) step, and
`Bksp` removes the step's whole statement. A step with no note can hold one.

| Section | When the step's statement is true |
| --- | --- |
| Stop When | The clip is done, as if it had played every repeat: the step and everything after it are not played, and the clip's follow action takes over. The clip plays again the next time its scene or another clip launches it. |
| Restart When | The pattern starts over from its first step, and the pass counts as one of the clip's repeats. A looping clip runs on, in passes of uneven length. The first step cannot hold one. |
| Mute When | The step does not sound, but still takes its draws. |

How they work:

- A step's statements are read as the step is reached, after it takes its
  draws, so a statement sees the value its own step drew. A Stop When on the
  first step ends the clip exactly on the edge of a pass.
- When several are true on one step, Stop When acts first, then Restart When,
  then Mute When.
- A looping clip whose pattern holds a Stop When ends when the statement comes
  true, and its scene can then end. An export gives up on a statement that
  never comes true after 9999 passes.

In an example scenario, a made-up draw AD holds the slots 1, 2 and 3 and moves
forward, and the scene resets it. A 16-step pattern marks Vel+=AD on step 8, a
rest, which takes AD's next value and has no note to change, and holds Stop
When `AD >= 3` on step 9. The clip plays the pattern twice, the first 8 steps
a third time, and is done: exactly two and a half times.

## Play Directions

`direction`, under `R`, sets the order the steps play in. Names follow a
hardware step sequencer.

| Direction | Order |
| --- | --- |
| forward | First step to last |
| reverse a | Step 1, then backward from the last |
| reverse b | Last step to first |
| alternate | Forward, then reverse |
| pendulum | Forward and back without repeating the ends |
| random | Any step |
| brownian | On 50% of the time, back 25%, stay 25% |
| eitherway | On or back, 50% each |

Whatever the direction, one pass lasts as long as playing forward, the last
step cut to fit, so a direction can't change how long a clip or scene is.
Positions carry on across repeats. The random directions draw their own
random numbers, apart from probability's, so changing a direction never
changes which notes probability drops. A clip can override the direction.

## Chord Selector

![The Chord Selector with the flyout of the Common scales
open](screenshots/chord_selector.svg)

The Chord Selector chooses a step's chord in one place. `ENTER` on the Chord,
Tension or Scale row opens it, as does `H` on a note of the piano roll. Five
lists stand side by side: the chord's quality, with `(single note)` at the
top and then the intervals; its inversion, with `(none)` for root position at
the top; its doubling, the notes played again an octave away, with `(none)` at
the top; its tensions, the notes added on top, such as a flat ninth; and the
scale the step borrows its notes from, with `(the clip's own)` at the top.
Under the lists it gives the chord, its notes and its doubling, and the
keyboard marks every note it plays. A chord progression's chord editor opens
the same selector without the doubling list.

| Key | What it does |
| --- | --- |
| Arrows | Up and Down move within a list, Left and Right from list to list, stopping at the edges. |
| `Tab` | Goes to the next list, and round to the first. |
| `Space` | On a tension, turns it on or off. |
| `Space`, `ENTER` | On a category of scales, opens its flyout; on `(the clip's own)`, borrows no scale. |
| `ENTER` | On a quality, an inversion, a doubling or a tension, takes the chord. |
| `ESC` | Cancels, changing nothing. |

The scale list holds categories: Common, Modes, Harm. & Melodic, Pent. &
Blues, Symmetric, Jazz, Mid-East/Europe, East Asia and India. A category opens
a flyout of its scale types, a box over the Chord Selector, a little down and
to the right. In the flyout, Up and Down move, `ENTER` picks a scale type and
closes it, and `ESC` or Left closes it unchanged. After a pick the cursor
goes to the qualities, so the next `ENTER` takes the chord, and the category
shows the scale type picked, as in `[ Common ▸ Major ]`. Common holds the six
scales most often borrowed from, which are also in their own categories.

As the choice moves, the lines under the lists give the chord's name in the
scale it is drawn from, its name in the clip's own scale when it borrows
another, and its exact notes. The pattern shows the chord at the same time:
the piano roll draws its other notes as thin green lines, and the rows show
the values in their cells. Cancelling puts the step back as it was.

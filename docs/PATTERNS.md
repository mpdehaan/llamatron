# Patterns

A pattern is a sequence of steps, such as a bass line or a drum beat. Clips
play patterns, and many clips can play the same one.

![The Patterns page](screenshots/patterns.svg)

## Patterns Page

Press `P` on the main screen. Patterns are in groups, with a tab for each. The
list shows each pattern's type, its steps, how long it lasts and how many
clips use it, in the set's order.

`Tab` moves between the row of tabs and the list. `PgUp` and `PgDn` change
tab.

| Key on a pattern | What it does |
| --- | --- |
| `A` | Adds a pattern to the group and opens it, after asking its [kind](#pattern-kinds). By default it is one bar long. Change its size with `S` in the editor. |
| `ENTER` | Opens the pattern |
| `L` | Listens to the pattern |
| `N` | Renames it |
| `C` | Copies it |
| `G` | Moves it to another group |
| `Bksp` | Deletes it, once nothing uses it |
| `M` | Moves it within its group. `↑↓` carry it and `ENTER` drops it. |
| `S` | Sorts the patterns by name |

| Key on the row of tabs | What it does |
| --- | --- |
| `A` | Adds a pattern to the group |
| `N` | Renames the group |
| `C` | Copies the group and its patterns |
| `Bksp` | Takes every pattern out of the group, after asking. No pattern is deleted. |

To make a group, use `[ New Pattern Group ]` on the `+ New` tab. A pattern
made on Arrange, on the clip page or by an import goes in a group named after
its track.

## Pattern Kinds

A pattern is one of three kinds, and plays only on tracks of its kind. The
kind cannot be changed.

| Kind | What it plays | Where it opens |
| --- | --- | --- |
| Normal | Notes and chords of a scale | The [piano roll](#piano-roll) |
| Drum (Single Voice) | One drum, whose notes tune it | The [rows](#rows-view) |
| Kit | All the drums of a kit | The [kit grid](#kit-grid) |

A pattern made from a clip is of its track's kind.

## Piano Roll

Normal patterns open on the piano roll. Each column is a step, and each row
is a note of the scale. `E3   3` is the E in octave 3, the scale's third
degree.

![The piano roll, on a bass pattern](screenshots/pattern_editor.svg)

### Piano Roll Keys

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the scale |
| `Home`, `End` | Go to the first or last step |
| `Space` or `ENTER` | Draws a note, or erases the one under the cursor |
| `E` | Chooses how long new notes are |
| `[`, `]` | Shorten or lengthen the note under the cursor |
| `H` | Chooses a chord for the note |
| `.` | Makes the note sharp, flat or natural |
| `X` | Splits the note at the cursor |
| `Bksp` | Erases the note |
| `G` | Makes the note grab its pitch from another track ([Grabbing Notes](CLIPS.md#grabbing-notes)) |
| `K` | Chooses the note's [keyswitches](#keyswitches) |
| `Tab` | Switches to the [rows](#rows-view) |

`S`, `R`, `M` and `L` also work here. See [Editor Keys](#editor-keys).

### Drawing

A held note is one unbroken bar. `█████│█████` is two notes, and `███████████`
is one. A note shorter than a step fills part of the cell.

Drawing a note inside a held note splits the held note. Drawing one over the
end of another shortens the earlier note. Drawing on a chord moves the chord
to the new note.

| Mark | Meaning |
| --- | --- |
| Thin lines | The other notes of a chord |
| A hollow bar, `░░░░░` | The written note of a chord that has an inversion. Its root plays an octave higher. |
| A row such as `D#3` | A note outside the scale. The row shows only while a note uses it. |
| `▓▓G▓▓` | A note that grabs its pitch |
| `◆` at the top | A step with keyswitches |
| Dim rows | Notes outside the track's octaves |

Set velocity, probability and other values on the [rows](#rows-view). Insert
and remove steps there also.

If the pattern plays in more than one scale, the rows show degrees without
note names.

## Rows View

Press `Tab` to see the pattern as rows of values. Drum (Single Voice) patterns
always use this view.

![The pattern editor's rows, on a bass
pattern](screenshots/pattern_editor_rows.svg)

The Degree row is a gauge, with a bar rising to each note's degree. A step
with no degree or note is a rest. A light `/` marks a value the step cannot
have. Steps that start a beat have a bold number.

Type digits to enter a number. The other keys depend on the row. A row shows
`▣` when it is on.

| Row type | Keys |
| --- | --- |
| Number | Digits, `[`, `]`, `ENTER` to type, `Bksp` for the default |
| On or off | `Space` or `ENTER`, `Bksp` for off |
| Choice | `Space` for the next, `[`, `]`, `Bksp` for none |

## Kit Grid

A Kit pattern is a grid of drum hits. Each row is a drum, and each column is a
step. Several drums can hit on one step.

The rows are the voices of the track's
[MechaDrum kit](synths/oscillators/MECHADRUM.md#mechadrum-kit), from Kick at the
bottom to Cowbell at the top. When the track plays FluidSynth or a MIDI device,
they are the drums of General MIDI, the lowest note at the bottom.

A light, medium or full block is a soft, medium or hard hit. The hit under the
cursor shows its velocity.

| Key | What it does |
| --- | --- |
| Arrows | Move along the steps, and up and down the drums |
| `Space` or `ENTER` | Adds a hit, as hard as the last one, or removes it |
| `[`, `]` | Make the hit softer or harder, by 5 |
| `Bksp` | Removes the hit |
| `Tab` | Moves between the drums and the lanes |
| `H` | Plays the drum under the cursor |
| `I` | Opens the kit's instrument settings at that drum |

`S`, `R`, `O` and `L` also work here. See [Editor Keys](#editor-keys).

### Kit Lanes

The lanes under the grid show the hits of one drum, the one marked with `❯` or
`•`. A `/` marks a step with no hit.

| Lane | What it does | Keys |
| --- | --- | --- |
| Velocity | How hard the hit is, from 1 to 127 | `[`, `]`, `ENTER` to type |
| Accent | Adds the track's and the instrument's Accent to the velocity | `Space` or `ENTER` |
| Chance | How often the hit plays, in percent. Empty is always. | `[`, `]`, `ENTER` to type, `Bksp` for always |

## Editor Keys

| Key | What it does |
| --- | --- |
| `ESC` | Goes back |
| Arrows | Move |
| `Home`, `End` | Go to the first or last step |
| `PgUp`, `PgDn` | Go to the previous or next section |
| `Tab` | Switches to the piano roll |
| `I` | Inserts a step before the cursor |
| `D` | Removes the cursor's step. On the Note row of a Drum (Single Voice) pattern, `D` types the note D, so move to another row first. |
| `S` | Sets the number of steps, from 1 to 4096 |
| `R` | [Reconfigures](#reconfigure) the pattern |
| `O` | Loads another pattern of the same kind over this one |
| `M` | [Munges](#munge) a Normal pattern |
| `L` | [Listens](#listen) to the pattern |
| `Space` on Degree | Adds or removes a note |
| `Space` or `ENTER` on an empty step of Note | Writes a C, as typing `C` does |
| `Bksp` on Degree | Clears the step |

### Listen

`L` plays the pattern over and over until `L` is pressed again. Edits are
heard on the next repeat. The sounding step is light yellow.

| The pattern | What it plays through |
| --- | --- |
| Opened from a clip | That clip's track |
| Played by a track in the song | The first such track on Arrange, from the left |
| Not played by any track | The [Default Preview Instrument](MODEL.md#song-page), which by default is the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind |

It plays in the scale of the first clip that uses it, or in the song's. If the
instrument cannot sound, the status line says why.

## Reconfigure

Press `R` to change the whole pattern.

| Choice | What it does |
| --- | --- |
| `load over` | Replaces the pattern with a copy of another of its kind |
| `step size` | How long a step is, such as 1/8. Blank uses the set's. |
| `time signature` | The pattern's own time signature. It changes which steps are marked as beats, and the grid in Live. Blank uses the song's. |
| `direction` | The order the steps play in. See [Play Directions](#play-directions). |
| `rename` | Renames the pattern |

### Munge

Press `M` for a list of ways to transform a Normal pattern. Press `Space` or
`ENTER` to open a heading, or type to search. `Ctrl+Z` undoes a munge.

`(cursor)` means the cursor's step matters, `(N)` asks for a number, and
`(pattern)` asks for another pattern. In the examples, the steps are A B C D E
F G H and the cursor is on C.

| Heading | Choice | What it does |
| --- | --- | --- |
| Clear | clear all except pitch | Clears everything but the notes, which become one step long |
| Clear | clear conditions | Clears every Stop When, Restart When and Mute When |
| Clear | clear chords | Clears every chord, leaving its root |
| Clear | clear every Nth step (N) | Makes a rest of every Nth step |
| Clear | crop (cursor) | Removes every step after the cursor |
| Copy | copy after to end (cursor) | A B C D E F G H C D E F G H |
| Copy | copy after to start (cursor) | C D E F G H A B C D E F G H |
| Copy | copy before to end (cursor) | A B C D E F G H A B C |
| Copy | copy before to start (cursor) | A B C A B C D E F G H |
| Copy | mirror | A B C D becomes A B C D D C B A |
| Other Patterns | interleave (pattern) | Alternates with another pattern's steps: A w B x C y |
| Other Patterns | splice after (pattern), splice before (pattern), splice (pattern, cursor) | Adds another pattern's steps at the end, at the start or at the cursor |
| Other Patterns | split into new patterns (N) | Makes new patterns of N steps each, such as `p1-split-1`. The original stays. |
| Pitch | apply voice leading (no octave shift) | Inverts each chord so that its notes move as little as possible from the one before |
| Pitch | apply voice leading (octave shift) | The same, and chords can also move by an octave |
| Pitch | invert melody (cursor) | Turns the melody upside down around the cursor's note |
| Pitch | randomize pitches | Shuffles the pitches and keeps the rhythm |
| Pitch | reverse pitches | Reverses the pitches and keeps the rhythm |
| Reorder | pivot (cursor) | Swaps what is before the cursor with what is after it |
| Reorder | randomize all | Shuffles the steps |
| Reorder | randomize after (cursor), randomize before (cursor) | Shuffles the steps from the cursor on, or up to it |
| Reorder | reverse all | Reverses the pattern |
| Reorder | reverse after (cursor), reverse before (cursor) | Reverses the steps after or before the cursor |
| Rhythm | divide long notes | Repeats a long note on every step it covered |
| Rhythm | join repeated notes | Joins neighboring notes of one pitch into a long note |
| Rhythm | randomize rhythm | Moves notes among the rests, keeping their order and length |
| Roll | roll left (cursor), roll right (cursor) | Rotates the steps up to the cursor left, so A B C becomes B C A. Rotates those from it right, so C D E F G H becomes H C D E F G. |
| Roll | roll left (N), roll right (N) | Rotates the pattern by N steps |
| Velocity and CCs | humanize velocity (N) | Moves each velocity at random by up to N |
| Velocity and CCs | smooth CCs | Fills the gaps between CC values evenly |
| Velocity and CCs | smooth velocity | Fills the gaps between velocities evenly |

## Rows and Sections

Below Degree and Octave, rows are in sections. `Space` or `ENTER` opens or
closes a heading. `PgUp` and `PgDn` move between headings. By default, Basics
and Timing are open, and the editor remembers which are open until llamatron
quits.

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
| Velocity | How hard the note plays, from 1 to 127. By default it is the track's Default velocity. |
| Accent | Adds the track's and the instrument's Accent to the velocity ([Tracks](TRACKS.md)) |
| Tie | Holds the note before it through this step. See [Ties](#ties). |
| Gate | How long the note sounds, as a fraction of a whole note, such as 1/16. By default it is one step. |
| Dot | `d` makes the gate dotted and `t` makes it a triplet |
| Glide | Slides into the next note, on a synth with glide on |

A note rings past later steps if its gate is long, and stops at the end of the
pattern.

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

Glide does nothing before a rest or before the same pitch. A glide step plays
only when the track's instrument plays glides: a built-in synth or a MIDI
instrument with its Glide on, or FluidSynth, which always plays them. Glide is
off by default.

Probability is the chance that a step plays. It is decided again on each
repeat, for each ratchet, and each time the song plays or exports. Edits made
while the song plays do not change what was already decided.

### Chords

Press `ENTER` on the Chord, Tension or Scale row to open the
[Chord Selector](#chord-selector). The status line shows the chord's notes.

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

On the rows, each slot has a row, which `Space` or `ENTER` turns on for a
step. On the piano roll, press `K`:

| Key | What it does |
| --- | --- |
| Up, Down | Move between slots |
| `Space`, or `0` to `9` | Turns a slot on or off |
| `ENTER` | Accepts |
| `ESC` | Cancels |

Slots show by number only, when tracks with different instruments play the
pattern. A slot with no note in the map sends nothing.

## Advanced

![The pattern editor on the advanced
rows](screenshots/pattern_editor_advanced.svg)

| Row | What it does |
| --- | --- |
| Probability | The chance that the step plays, from 0 to 100. The default is 100. |
| Ratchet | Repeats the note 1 to 16 times within the step |
| Ratchet Offset | Moves each repeat along the scale by this much, from -24 to 24. In a drum pattern it moves by half steps. |
| Grab | Plays the note another track played most recently. See [Grabbing Notes](CLIPS.md#grabbing-notes). |

## CCs

![The pattern editor on the CC rows](screenshots/pattern_editor_cc.svg)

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

Press `R` and choose `direction`. A clip can use another direction on its
page.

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

## Chord Selector

![The Chord Selector with the flyout of the Common scales
open](screenshots/chord_selector.svg)

Press `ENTER` on the Chord, Tension or Scale row, or `H` on the piano roll.
There are lists for the chord, its inversion, its doubling, its tensions and
the scale it is borrowed from. The chord's name and notes show under the lists
and on the keyboard.

| Key | What it does |
| --- | --- |
| Arrows | Move within a list and between lists |
| `Tab` | Goes to the next list |
| `Space` on a tension | Turns it on or off |
| `Space` or `ENTER` on a group of scales | Opens it. `ENTER` chooses a scale, and `ESC` or Left closes it. |
| `ENTER` | Accepts the chord |
| `ESC` | Cancels |

The pattern shows the chord as it is chosen. Cancel to put it back.

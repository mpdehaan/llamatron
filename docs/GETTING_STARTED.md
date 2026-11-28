# Getting Started

This page covers starting llamatron, the screen layout, the keys that work
everywhere, the main screen, opening and saving, and building a first song. It
assumes llamatron is installed ([Installing](INSTALLING.md)).

## Starting llamatron

```
./llamatron.sh                                   # a new set with one song, called untitled, playing a starter pattern
./llamatron.sh examples/learning/08_tie.yml         # open a set file
```

Start llamatron from the project folder for now. The Open page starts in
`examples/` when the current folder has one, and new sets are saved into
`songs/` there. Exports are written beside the set's file.

A file holds a set of songs, like the songs of one concert. The patterns,
scales, generators, chains, grooves and instruments belong to the set and are
shared by every song; each song has its own tempo, scale, groove, tracks,
draws and scenes.

[A video of moving around the
tracker](https://www.youtube.com/watch?v=JAswLZ8CGzk) is on YouTube. It was
made with an early build, so some pages look different now.

## Screen Layout

Every screen has, from top to bottom:

- **The header:** at the left the crumbs, such as `PATTERNS › lead` or
  `GENERATORS › my arp › OFFSETS`, or `MAIN SCREEN`; `llamatron` in the
  middle; at the right the open set, such as `set: first.yml`, or
  `set: (unsaved)` before its first save, with the save mark: `● unsaved` for
  a set with no file yet, `● unsaved changes` for a set changed since it was
  saved or opened, and `○ saved` otherwise. Under the set is the current song,
  with how long the song, scene, clip or pattern on the page lasts. The
  version is in the About dialog, `F3`.
- **The page:** `▶` marks the cursor's row, the arrow keys move it, and
  `ENTER` opens or edits what is marked, so no key need be known to get
  around. Grids mark the selected cell their own way: the pattern editor in
  reverse video, the piano roll by shading the note under the cursor, Arrange
  with a double-lined box, and the main screen with a box around the cell.
  Keys and buttons, the things that act, are in reverse video.
- **The status line:** one dim line saying what the last key did when that
  isn't obvious, such as where a save or export went, what an undo undid or
  why a key did nothing. The next key clears it.
- **The legend:** the page's own keys as reversed labels, changing with what
  is under the cursor. The keys that work on every page are listed only in
  `F1`, with the page's own.

## Global Keys

| Key | What it does |
| --- | --- |
| `Ctrl+S` | Saves the set. |
| `Ctrl+O` | Opens another set, and comes back to the page it was pressed on. |
| `Ctrl+X` | Exports the current song ([Exporting](EXPORTING.md)). |
| `Ctrl+T` | The emergency stop for real-time playback: stops whatever plays and sends note offs, all notes off and all sound off on every channel the set's instruments use, on every connected device, whether or not anything is known to be playing. The status line says what was silenced. |
| `Ctrl+Z`, `Ctrl+Y` | Undo and redo. Only changes to the set count, never moving around: typing into a cell is one change until the cursor moves, a munge is one change, and the notes count when their Save button is pressed. If an undo renames what a page shows, the page shows it under its other name; if an undo takes it away, the tracker goes back to the page it was opened from and says so. |
| `F1` | Every key that works on the page, the everywhere keys above the page's own, including keys left off the legend, such as `Home`, `End` and `/`. |
| `Ctrl+C` | Quits at once, from any page or dialog, without asking about unsaved changes, closing FluidSynth and the MIDI connections as quitting does. |
| `F2` | Renames what the page shows or what the cursor is on, as `N` does. |
| `F3` | About llamatron: its version, build time, location and license. |

On a Mac, `F1`, `F2` and `F3` are `Fn`+`F1`, `Fn`+`F2` and `Fn`+`F3` unless
System Settings sets the function keys as standard keys.

## Keyboard Control

These hold on every page:

- `ESC` goes back one page at a time and never quits; in a dialog it cancels.
  Every legend starts with it, then the arrows, then the keys always there,
  then the rest.
- `Q` quits, from the main screen only. With unsaved changes it asks first,
  and `ENTER` quits without saving.
- A cursor stops at the edges; holding an arrow goes to the end and no
  further.
- `[` (dec) and `]` (inc) step any value: a number down and up, a cycle of
  choices back and forward, a gate shorter and longer; on the piano roll they
  shrink and stretch the note under the cursor. `-`, `+` and `=` do the same,
  off the legend.
- Anything on or off answers to `Space` and `ENTER` alike, shown as one key,
  `Space/ENTER`. A row with a short cycle of choices, such as Dot or Note+=AD,
  goes to the next choice on either.
- Upper and lower case are the same key, as are `Bksp` and `Delete`.
- Nothing is saved or exported unasked.

**Lists.** Up and Down move. A list that can be added to has a `+ (New)` row
at the bottom, where `ENTER` adds, as `A` does. `/` searches as one types:
the rows shrink to those containing the text, `Tab` completes, `ENTER` keeps
the place and `ESC` returns to the whole list. Deleting something in use is
refused, with a list of what uses it; otherwise it asks first. Every list to
pick from is sorted by name, while the pages keep the file's order until `S`
sorts them for good.

**Settings pages.** Up and Down move to a setting, `[` and `]` change it,
`ENTER` types a value or opens a list, and `Bksp` clears it where that makes
sense. The legend says what `Bksp` brings back, as the setting then shows it:
`from song` where the song's value takes over, `(none)`, or the default. A
page with many settings groups some into sections: a heading reads
`+ Density` closed and `- Density` open, `Space` or `ENTER` toggles it, and
`PgUp` and `PgDn` jump between headings. Sections start closed and stay as
left, by name, while the tracker runs; a closed heading says `(set)` when
anything inside holds a value. Most settings pages, such as the clip page,
keep their settings in a box of tabs instead: `Tab` goes to the row of tabs
and back into the box, Left and Right (or `[` and `]`) choose a tab, and Down
goes into it. From anywhere in the box, `PgUp` and `PgDn` choose the tab
before or after. Inside a tab, Up and Down keep to a column, leaving the box
at its foot, and Left and Right go to the setting beside in the next column;
Left and Right never change a value on a settings page.

**Dialogs.** In a list, `ENTER` chooses, `ESC` cancels, typing searches and
`Tab` completes. In a text prompt, Left and Right move the cursor, which
starts at the end, `Bksp` erases before it, `ENTER` finishes and `ESC`
cancels. In a question, Left and Right move between the `YES` and `NO`
buttons, `ENTER` presses the marked one, and `ESC` means no.

## Main Screen

![The main screen, showing minimal_techno](screenshots/main.svg)

The main screen is one block of buttons, the same size in every window:
Arrange across the top; under it three rows of three, Songs, the Wizard and
Patterns; Scales, Generators and Draws; Grooves and Instruments; and a bar
holding Open, Save, Import, Export, File/Global and Quit. While a song plays,
the header shows a play mark and a clock beside the song's length. Press a
cell's letter, or move the box with the arrows and press `ENTER`. A cell whose
page is a list counts what the set holds there. The box stays where it was
when `ESC` comes back.

| Key | Page | What it is for |
| --- | --- | --- |
| `F` | File/Global | The set's title, author, description, notes and defaults, with New and Save As |
| `S` | Songs | The songs in the set, and which one is current |
| `W` | Wizard | The [Song Wizard](WIZARD.md), which makes a whole song from a few choices; it returns in a later version, and the key says so |
| `P` | Patterns | The notes, in a grid of steps, shared by every song |
| `G` | Generators | Every kind of generator, and the chains of them that clips, scenes and tracks run |
| `Z` | Scales | The named scales that songs, scenes and clips use |
| `V` | Grooves | Swing and other timing feels |
| `I` | Instruments | The built-in synths, MIDI devices and channels, or FluidSynth, that tracks play through in real time |
| `D` | Draws | AD to HD, eight short lists of numbers that pattern steps take from in turn, in the current song |
| `A` | Arrange | The scenes, tracks and clips of the current song, where the song plays |
| `O`, `X`, `L` | Open, Export, Load MIDI | On this screen alone, without Ctrl |
| `Q` | Quit | Asks first only when there are unsaved changes |

Draws and Arrange edit the current song, which the Songs page picks. Patterns,
Chains, Generators, Scales, Grooves and Instruments belong to the set, so
every song sees a change there.

## Screen Map

Every screen opens from the main screen, and `ESC` goes back up the map one
step at a time. `Ctrl+O` opens the Open page from every page, so it is drawn
from the main screen. An arrow's label is the key that opens the screen; an
arrow with no label is a screen opened with `ENTER` on a list's item, or in
more than one way. The map is generated from the code.

<!-- generated by internal_tools/make_diagrams.py: screens -->
```mermaid
flowchart TD
    MainPage["Main screen"]
    ArrangePage["Arrange"]
    DrawsPage["Draws"]
    FilePage["File/Global"]
    GeneratorsPage["Generators"]
    GroovesPage["Grooves"]
    InstrumentsPage["Instruments"]
    OpenPage["Open"]
    PatternsPage["Patterns"]
    ScalesPage["Scales"]
    SongsPage["Songs"]
    ClipPage["Clip"]
    PatternEditor["Pattern editor"]
    ScenePage["Scene"]
    TrackEditor["Track editor"]
    NotesPage["Notes"]
    GrooveEditor["Groove editor"]
    InstrumentEditor["Instrument editor"]
    ScalePage["Scale"]
    SongPage["Song"]
    ArrangePage --> ClipPage
    ArrangePage --> PatternEditor
    ArrangePage --> ScenePage
    ArrangePage --> TrackEditor
    ClipPage --> PatternEditor
    FilePage --> NotesPage
    GroovesPage --> GrooveEditor
    InstrumentEditor --> PatternEditor
    InstrumentsPage --> InstrumentEditor
    MainPage -- "A" --> ArrangePage
    MainPage --> DrawsPage
    MainPage -- "F" --> FilePage
    MainPage -- "G" --> GeneratorsPage
    MainPage -- "V" --> GroovesPage
    MainPage -- "I" --> InstrumentsPage
    MainPage -- "Ctrl+O" --> OpenPage
    MainPage -- "P" --> PatternsPage
    MainPage -- "Z" --> ScalesPage
    MainPage -- "S" --> SongsPage
    PatternsPage --> PatternEditor
    ScalesPage --> ScalePage
    SongsPage --> SongPage
```
<!-- end of the generated diagram -->

## Opening and Saving

- **`Ctrl+S` saves** the set. The first time, it asks for a file name,
  starting from `songs/untitled.yml`, adds `.yml` if left off, and makes
  folders as needed. A protected set, such as a demo, is never written over: a
  dialog offers to save an unprotected copy under another name. The
  File/Global page's Protected setting turns protection off. Saving writes
  nothing when the file already holds exactly what it would save, and asks
  before writing over a file something else has changed since it was opened.
- **Save As**, a button on the File/Global page, saves under a new name,
  asking before replacing another file.
- **`Ctrl+O` opens** a set file. The Open page starts in `examples/`, folders
  shown with a trailing slash, such as `learning/`: `ENTER` opens a file or
  goes into a folder, and `../` goes up. The page returns to the folder it
  last showed until llamatron is closed. A file holding values llamatron can't
  use, such as a velocity of 200 typed by hand, opens only after a dialog
  lists each with the value that takes its place: the nearest number allowed,
  the longest length allowed, or the default. `YES` opens the set with those
  changes, marked unsaved, the file unchanged until saved; `NO` opens nothing.
  Anything else wrong, such as a clip naming a missing pattern, is refused
  with a message saying where.
- **New**, a button on the File/Global page, starts a new set with one song
  called `untitled` whose first track plays a starter pattern.
- **`Ctrl+X` exports** the current song ([Exporting](EXPORTING.md)), and
  **`L` (Load MIDI) imports** a MIDI file as a new song
  ([Importing](IMPORTING.md)).

Opening, starting a new set and quitting ask first when there are unsaved
changes.

## First Song

This section builds a short song with a melody and a kick drum. A clip needs
its pattern and its track first, so the order matters.

### 1. Check Song Settings

Start `llamatron` with no file. The new set has one song, `untitled`, which
already plays: its main track, `main1`, plays `pattern-1`, a bar of
sixteenths with the scale's root on each beat, in its one scene, `scene-1`,
and its drum track, `drum1`, waits for a clip. Press `S` for Songs, which
lists the set's songs and marks the current one with `●`:

![The Songs page](screenshots/songs.svg)

Press `ENTER` on the song to open its settings:

![A song's settings](screenshots/song.svg)

A new song is 120 BPM in C major; the pictures show a demo's song. Change the
tempo with `[` and `]`, or press `ENTER` and type a number, then press `ESC`
twice to go back.

### 2. Melody

Press `P` for Patterns, then `A`, and name the pattern `lead` in place of the
offered `pattern-2`. The pattern editor opens on its piano roll with one bar
of empty steps, 16 in 4/4, each a sixteenth note. Each row is a note of the
scale, labeled down the left, such as `E3   3` for the E in octave 3, the
scale's third degree. The cursor starts on the root, `C3`, at step 1.

1. Press Up twice, to `E3`, and press `Space`. Press Right, then Down once to
   `D3` and `Space`; Right, Down to `C3` and `Space`; Right, Up to `D3` and
   `Space`.
2. `Space` places a note one step long, drawn as a bar, and never moves the
   cursor, so press Right. A step with no note is a rest.
3. `Bksp` on a note takes it out.

`]` on a note drags its end through one more step and `[` takes a step back
off; `E` chooses how long placed notes are. The line under the grid describes
the note under the cursor, such as `Step 1: E3 in C_major, gate 1/16`. `Tab`
shows the same notes as rows of values, where the Gate row sets lengths finer
than whole steps. [Patterns](PATTERNS.md) describes the editor in full. Press
`ESC` to go back to the list.

### 3. Drum Pattern

Press `A` again and name this one `kick`. Press `R` and choose `drum on`: the
top row is now Note, which takes note letters rather than degrees, since drums
follow no scale. Type `C` on steps 1, 5, 9 and 13. A drum note goes in the
set's default drum octave, octave 1 as Live labels it, so `C` is C1, MIDI note
36, the first pad of a Drum Rack. Press `ESC` twice for the main screen.

### 4. Tracks

Press `A` for Arrange. A new song has a main track, `main1`, and a drum track,
`drum1`, across the top, and one scene, `scene-1`, down the side. Press Up
onto `main1`'s name, then `ENTER`, and rename it `lead` on the Name field.
Press `ESC`, then rename `drum1` to `drums` the same way. `I` on a track's
name adds another track of its kind after it.

### 5. Scene Arrangement

Scenes are rows and tracks are columns, and a `+` is an empty cell where a
clip can go.

1. Move onto `scene-1`'s `lead` cell and press `ENTER`. Choose `lead`; the
   clip page opens.
2. Set Repeat to 4 with `]`, so the melody plays four times, and press `ESC`.
3. Move onto the `drums` cell, press `ENTER` and choose `kick`. Select Loop
   and press `Space` to turn it on, so the kick plays as long as the melody.
   Press `ESC`.

A scene lasts as long as its longest clip that doesn't loop, so every scene
needs at least one clip that doesn't. The grid marks the clips: `lead ×4`
repeats and `kick ∞` loops. For a second section, `C` on the scene's row
copies the scene below it; then change its clips. [Arrange](ARRANGE.md)
describes the page in full.

### 6. Playing, Saving and Exporting

On Arrange, move to the corner over the scene names, where `▶ song` shows,
and press `Space`: each track plays through the instrument it was made with,
and the song keeps playing during changes, on any page. `Space` on the corner
again stops it. Press `Ctrl+S` and type a name such as `songs/first.yml`. To
finish the song in a DAW, press `Ctrl+X`, choose Ableton Live set, open
`songs/first_untitled.als` in Live and put an instrument on each track. To
name the song something better than `untitled`, press `S` for Songs and `N`
to rename it first.

[Concepts](CONCEPTS.md) comes next: moving a figure through chords, shaping
sections, adding randomness and performing.

The demos in `examples/learning/` are numbered in the order to learn them,
each teaching one feature a scene at a time; [About Demos](DEMOS.md) lists
them in that order.

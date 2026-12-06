# Getting Started

This page covers the screen, the keys, opening and saving, and building a
first song. See [Installing](INSTALLING.md) to install llamatron.

## Starting llamatron

Start llamatron from the project folder:

```
./llamatron.sh                                   # a new set
./llamatron.sh examples/learning/08_tie.yml      # open a set
```

A new set has one song, called `untitled`, which plays a starter pattern.

A set is one file, and can hold several songs. Its songs share patterns,
scales, generators, chains and grooves. Each song has its own tempo, scale,
groove, tracks, draws and scenes.

[A video of moving around the
tracker](https://www.youtube.com/watch?v=JAswLZ8CGzk), made with an early
build, is on YouTube.

## Screen Layout

From top to bottom, every screen has:

- **The header.** The middle shows the open set and, under it, the current
  song. The right shows whether the set is saved. `● unsaved` means the set
  has no file yet. `● unsaved changes` means it changed since it was saved.
  `○ saved` means it is up to date. Under that is how long the song, scene,
  clip or pattern on the page lasts. A colored strip under the header names
  the current page.
- **The page.** A blue `❯` marks the cursor's row. Move it with the arrow
  keys, and press `ENTER` to open or edit that row. Arrange marks its cell with
  a double-lined box, the main screen with a box, and the pattern editor with
  reverse video or shading.
- **The status line.** This reports what the last key did, or why it did
  nothing. The next key clears it.
- **The legend.** This lists the keys for the page and for what is under the
  cursor. Press `F1` for every key.

## Global Keys

These keys work on every page.

| Key | What it does |
| --- | --- |
| `Ctrl+S` | Saves the set. |
| `Ctrl+O` | Opens another set. |
| `Ctrl+X` | Exports the current song ([Exporting](EXPORTING.md)). |
| `Ctrl+T` | Emergency stop. Stops playback and silences every connected MIDI device that the set uses. Use it when a note is stuck. |
| `Ctrl+Z`, `Ctrl+Y` | Undo and redo changes to the set. |
| `F1` | Lists every key that works on the page. |
| `N` | Renames what the page shows or what the cursor is on. `N` does nothing else anywhere. |
| `F3` | Shows the version, build time, location and license. |
| `Ctrl+C` | Quits at once, without asking about unsaved changes. |

On a Mac, hold `Fn` with `F1` and `F3`, unless System Settings makes the
function keys standard keys.

## Keyboard Control

- `ESC` goes back one page, or cancels a dialog. It never quits.
- `Q` on the main screen quits. It asks first when there are unsaved changes.
- `[` lowers a value and `]` raises it. On the piano roll they shorten and
  lengthen the note under the cursor. `-`, `+` and `=` do the same.
- `Space` or `ENTER` turns a setting on or off.
- Upper and lower case letters are the same key. So are `Bksp` and `Delete`.
- Nothing is saved or exported until asked.

### Lists

Move with Up and Down. To add an item, press `A`, or press `ENTER` on the
`+ (New)` row at the bottom.

Press `/` to search, and type part of a name. `Tab` completes the name,
`ENTER` goes to it and `ESC` shows the whole list again.

A list page shows items in the file's order. Press `S` to sort them by name
permanently. Lists to choose from are always sorted.

An item that is in use cannot be deleted. A dialog shows what uses it.

### Settings Pages

Move to a setting with Up and Down. `[` and `]` change its value. `ENTER`
types a value or opens a list of choices. `Bksp` clears it, and the legend
shows what it will go back to, such as `from song`, `(none)` or the default.

Settings are grouped in tabs on most pages:

- `Tab` moves between the row of tabs and the settings.
- Left and Right choose a tab when the cursor is on the row of tabs.
- `PgUp` and `PgDn` change tab from anywhere in the box.
- Left and Right move between columns inside a tab. They never change a value.

Other pages group settings in sections. `+ Density` is closed and `- Density`
is open. Press `Space` or `ENTER` to open or close one. `PgUp` and `PgDn` jump
between headings. A closed heading shows `(set)` when a setting inside it has
a value. Sections are closed by default, and stay as they were left until
llamatron quits.

### Dialogs

| Dialog | Keys |
| --- | --- |
| List | Type to search, `Tab` completes, `ENTER` chooses and `ESC` cancels. |
| Text | Left and Right move the cursor, `Bksp` erases, `ENTER` accepts and `ESC` cancels. |
| Question | Left and Right move between the buttons, `ENTER` presses one and `ESC` answers no. |

## Main Screen

![The main screen, showing minimal_techno](screenshots/main.svg)

Press a letter to open a page, or move the box with the arrows and press
`ENTER`.

| Key | Page | What it is for |
| --- | --- | --- |
| `A` | Arrange | Putting clips on tracks and scenes, and playing the song |
| `S` | Songs | Adding songs, and choosing the current one |
| `W` | Wizard | The [Song Wizard](WIZARD.md), which makes a new song from a few choices |
| `P` | Patterns | Writing notes |
| `Z` | Scales | Defining the scales that songs, scenes and clips use |
| `G` | Generators | Building generators and chains that change how patterns play |
| `D` | Draws | Editing AD to HD, eight lists of numbers that pattern steps can use |
| `V` | Grooves | Editing swing and other timing feels |
| `M` | Mixers | Setting the [mixers](MIXERS.md) the built-in synths play through |
| `F` | File/Global | Editing the set's title, notes and defaults |
| `O`, `X`, `L` | Open, Export, Load MIDI | Opening, exporting and importing |
| `Q` | Quit | Leaving llamatron |

Arrange and Draws edit the current song. The other pages edit things that
every song in the set shares.

## Screen Map

An arrow's label is the key that opens the screen. An arrow with no label is a
screen opened with `ENTER`. `ESC` goes back. `Ctrl+O` opens the Open page from
any page.

<!-- generated by development/scripts/make_diagrams.py: screens -->
```mermaid
flowchart TD
    MainPage["Main screen"]
    ArrangePage["Arrange"]
    DrawsPage["Draws"]
    FilePage["File/Global"]
    GeneratorsPage["Generators"]
    GroovesPage["Grooves"]
    MixersPage["Mixers"]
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
    TrackEditor -- "I" --> InstrumentEditor
    ClipPage --> PatternEditor
    FilePage --> NotesPage
    GroovesPage --> GrooveEditor
    InstrumentEditor --> PatternEditor
    MainPage -- "A" --> ArrangePage
    MainPage --> DrawsPage
    MainPage -- "F" --> FilePage
    MainPage -- "G" --> GeneratorsPage
    MainPage -- "V" --> GroovesPage
    MainPage -- "M" --> MixersPage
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

| To | Do this |
| --- | --- |
| Save | Press `Ctrl+S`. A new set asks for a file name, starting with `songs/untitled.yml`. |
| Save under another name | Press `F` for File/Global and choose **Save As**. |
| Open | Press `Ctrl+O`, then `ENTER` on a file or folder. `../` goes up a folder. The page starts in `examples/`. |
| Start a new set | Press `F` for File/Global and choose **New**. |
| Export | Press `Ctrl+X` ([Exporting](EXPORTING.md)). |
| Import a MIDI file | Press `L` on the main screen ([Importing](IMPORTING.md)). |

Opening, starting a new set and quitting ask first when there are unsaved
changes.

The demos are protected and cannot be saved over. Saving one offers an
unprotected copy under another name. Protect any other set with the Protected
setting on the File/Global page.

If another program changed the file since it was opened, saving asks first.

A file edited by hand may hold values that llamatron cannot use, such as a
velocity of 200. A dialog lists each one with the value that would replace it.
`YES` opens the set with those changes, and `NO` opens nothing. The file
itself does not change until it is saved. Any other mistake, such as a clip
naming a missing pattern, shows a message saying where it is.

## First Song

This section builds a short song with a melody and a kick drum.

### 1. Check Song Settings

Start `llamatron` with no file. Press `S` for Songs. The current song is
marked `●`:

![The Songs page](screenshots/songs.svg)

Press `ENTER` on the song to open its settings:

![A song's settings](screenshots/song.svg)

By default, a new song is 120 BPM in C major. The pictures show a demo's song.
Change the tempo here with `[` and `]`, or press `ENTER` and type a number.
Press `ESC` twice.

### 2. Melody

Press `P` for Patterns, then `A`, and name the pattern `lead`. The piano roll
opens with 16 empty steps, each a sixteenth note. Each row is a note of the
scale. `E3   3` is the E in octave 3, which is the scale's third degree. The
cursor starts on `C3` at step 1.

1. Press Up twice to reach `E3`, and press `Space` to place a note.
2. Press Right, then Down to `D3`, and press `Space`.
3. Press Right, then Down to `C3`, and press `Space`.
4. Press Right, then Up to `D3`, and press `Space`.

`Space` does not move the cursor, so press Right to go on. A step with no note
is a rest. `Bksp` removes the note under the cursor.

`]` makes a note longer and `[` makes it shorter. `E` chooses how long new
notes are. `Tab` shows the same notes as rows of values.
[Patterns](PATTERNS.md) describes the editor in full. Press `ESC` to go back
to the list.

### 3. Drum Pattern

Press `A` again and name this pattern `kick`. Set Kind to `Drum (Single
Voice)` and press `ENTER`. This kind of pattern takes note letters, because
drums do not follow a scale.

Type `C` on steps 1, 5, 9 and 13. By default, a drum note goes in octave 1, so
`C` is C1, MIDI note 36, the first pad of a Drum Rack. Change the octave with
Drum octave on the File/Global page. Press `ESC` twice for the main screen.

### 4. Tracks

Press `A` for Arrange. Tracks are across the top and scenes are down the side.
A new song has a main track, `main1`, and one scene, `scene-1`.

1. Press Up onto `main1`'s name and press `ENTER`. Rename it `lead` on the
   Name field, and press `ESC`.
2. Press Right to the last `+` and press `ENTER`. Choose `Drum (Single Voice)`.
   The new track is `drum1`.
3. Rename `drum1` to `drums` the same way.

To add another track, press `ENTER` on a `+`. By default, a new Normal track
uses the Synth engine with the Basic oscillators. A new drum track uses the
Synth engine with MechaDrum, the drum machine, as one drum or as a kit. Change
the sound on the Instrument side of the track page.

### 5. Scene Arrangement

Each cell can hold a clip, which plays a pattern. A `+` is an empty cell.

1. Move to `scene-1`'s `lead` cell and press `P`. Choose `lead`, then press
   `ENTER` on the clip to open the clip page.
2. Set Repeat to 4 with `]`, so the melody plays four times. Press `ESC`.
3. Move to the `drums` cell, press `P` and choose `kick`. Press `ENTER` on the
   clip, select Loop and
   press `Space` to turn it on, so the kick plays for the whole scene. Press
   `ESC`.

The grid shows `lead ×4` for a clip that repeats and `kick ∞` for a clip that
loops. A scene lasts as long as its longest clip that does not loop, so every
scene needs one.

To make a second section, press `C` on the scene's name to copy it, then
change its clips. [Arrange](ARRANGE.md) describes the page in full.

### 6. Playing, Saving and Exporting

On Arrange, move to the top left corner, where `▶ song` shows, and press
`Space`. The song keeps playing while it is edited, on any page. Press `Space`
on the corner again to stop.

Press `Ctrl+S` and type a name such as `songs/first.yml`.

To finish the song in a DAW, press `Ctrl+X` and choose Ableton Live set. Open
`songs/first_untitled.als` in Live and put an instrument on each track. To
rename the song first, press `S` for Songs and then `N`.

[Concepts](CONCEPTS.md) comes next. The demos in `examples/learning/` are
numbered in learning order, and [About Demos](DEMOS.md) lists them.

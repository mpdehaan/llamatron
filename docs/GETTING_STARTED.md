# Getting Started

This page covers the screen, the basic keys and clicks, opening and saving,
and building a first song. See [Installing](INSTALLING.md) to install
llamatron.

## Starting llamatron

Start llamatron from the project folder:

```
./llamatron.sh                                   # a new set
./llamatron.sh examples/learning/08_tie.yml      # open a set
```

llamatron plays through the computer's default sound output until you choose
another in the Global window. See [Audio Output](MODEL.md#audio-output). To play
through another output for one run only, name it as llamatron starts:

```
./llamatron.sh --list-audio-outputs                     # list the outputs and quit
./llamatron.sh --sound-output Headphones songs/first.yml  # play through one of them
```

`--list-audio-outputs` prints each sound output's name on a line of its own
and quits without opening llamatron. Give `--sound-output` the name as it is
printed, with its number where two outputs have the same name, such as
`"USB Audio (2)"`.
[MIDI Output](MIDI_OUTPUT.md#llamatron-setup) lists the MIDI ports, and
[Exporting](EXPORTING.md#command-line-export) exports from the command line.

llamatron opens on Arrange, at nine tenths of the screen's size. It cannot be
made smaller than 1024 by 800 pixels. A new set has one song, called `song-1`, with a
melodic track `main1`, a drum kit track `drum1` and one scene, `scene-1`. The
scene plays a starter pattern, `pattern-1`, on `main1`.

A set is one file, and can hold several songs. Its songs share patterns,
scales, mixers and grooves. Each song has its own tempo, scale,
groove, tracks, draws and scenes.

## Screen Layout

![Arrange, with the patterns listed in the sidebar](screenshots/arrange.png)

**The top bar.** From the left:

- `+`, which starts a new set, and Open… (`Ctrl+O`).
- The set's file name, with Save (`Ctrl+S`) at its end. A set with no file yet
  shows `(unsaved set)`. Save also saves a copy of a set that is saved already.
- The gear (`Ctrl+F`), which opens the
  [Global window](MODEL.md#global-settings).
- Import MIDI (`Ctrl+I`) and Export (`Ctrl+E`).
- The eighth notes, which open the page of the current song, with its tempo and
  scale on the Song Settings tab ([Song Settings](MODEL.md#song-settings)).
- The current song's name with a `▼`. Click it to open the window Songs, to
  choose another song, add one or delete one ([Songs](MODEL.md#songs)).
- The current song's tempo, such as `120 BPM`. Click it to type another.
- Patterns (`Ctrl+P`), Scales (`Ctrl+L`), Mixers (`Ctrl+M`), Draws
  (`Ctrl+D`) and Grooves (`Ctrl+R`), each of which opens its list in the
  sidebar.
- The paint roller, which changes the color of the display between green and
  blue, also with `Ctrl+K`. Dialogs have the other color. llamatron starts in
  the color you last chose.
- The power button, which is only a cosmetic simulation. It darkens the
  display as if the box were switched off, while the program runs on and
  nothing is lost. Any key or click switches it back on.

A window narrower than 1100 pixels has no room for the paint roller and the
power button, and shows neither. `Ctrl+K` still changes the color.

In the right corner:

- The clock. It shows the length of the song, and the time while something
  plays, with `(clip)` or `(preview)` under it where that is not the song.
  Point at it while the song plays to see how long it lasts, or what loops.
- Play, Stop, and Silence, the cross, which stops every sound at once.
  Play plays what the page shows: the song on Arrange, the song from its
  scene on a scene's page, and the clip, pattern, scale or instrument on its
  own page, over and over. The pages of a clip's pattern and instrument play
  the clip. Play glows while something plays, and a click on it then stops
  it.

**The second bar.** Under the top bar, the llama's button, `HOME`, shows Arrange
from any page, as `Ctrl+A` does. It has a lighter color while Arrange is shown.
After it is a button for each thing the page belongs to, in this order:
Scene, Track, Clip and Pattern. Open a clip from Arrange, and its
scene, its track and the clip are all there. Click one to show its page,
and another to go on to that, as often as you like. The button of the page
shown has the lighter color. The button of a scale, a mixer, a draw or a groove
comes before Scene. A name too long for its button ends in `…`, and
the whole name shows under the pointer. At the right end are the
[Recording and Audition](MIDI_INPUT.md#recording-and-audition-buttons) buttons,
for a MIDI keyboard, and two squares, `?` over `L`. A click on the black edge of
the window beside a button of either bar, or between that edge and the button,
presses that button.

**Messages.** A message in a small box at the bottom, in the middle of the page,
says what the last key or click did, or why it did nothing. The next key or
click takes it away.

**The sidebar.** Click Patterns, Scales, Mixers, Draws or Grooves
in the top bar to open its list at the left, which moves the page over. The
button is lit while its list is open. Click it again, or the arrow beside the
name of the list, to close the list, or click another to show that list. While
the page shows an item opened from a list, another list shows the item you
last opened from it, or its first. On Arrange, and on a page opened from
Arrange, the page does not change. llamatron starts with every list closed. A
list has a search box over it and buttons under it. In Patterns, the patterns
of each group are under the group's heading, which starts with `▾`. Click the
`▾` to fold the group, and the `▸` to open it again. Click a row, or press
`ENTER` on it, to open its page. Drag a pattern onto a cell of Arrange to put
a clip of it there. When the list has more rows than fit, a thin track at
its right edge shows how far down the list you are.

**The page.** A page with tabs shows them across its top. `ESC` shows the page
you looked at before. It shows each page once, however often you went back and
forth between them, and Arrange at the end.

**The legend.** The square marked `L` in the second bar shows and hides the
legend at the bottom, a list of the keys that act where the cursor is,
such as `L Loop` on a scene's name on Arrange. It starts with `ESC Back`. Keys
that work on every page, such as `Ctrl+S`, are left to Help. Click an entry to
give its command, as its key does. While a window or a dialog is open, the
legend lists its keys in place of the page's, such as `ESC Close` and
`Tab Next part`. llamatron shows the legend the first time it starts, and
after that as you left it.

**Help.** The square marked `?` over it opens Help, as `F1` does. Help lists
the keys of the page shown and shows About.

## Basic Keys and Clicks

- The arrows move the cursor. Left from the page's left edge goes to the
  sidebar's list while one is open, and Right comes back.
  Up from the top of the page goes to the second bar, where Left and Right move
  along the bar and `ENTER` presses a button. Where one button is over another at
  its right end, Up and Down go between them. Up again goes to the top bar's
  buttons.
  Down from the bottom of the page goes to its own buttons, where it has any.
- `ENTER` opens what the cursor is on, or edits its field. On a field of
  choices it opens the picker of choices.
- In a list of 10 choices or more, type part of a name to narrow the list to
  the choices that contain it. `Bksp` takes the last letter away. The list of songs
  and the list of General MIDI sounds are not searched, their letters being keys
  of their own.
- `[` and `]` step a value down and up. A setting that says how much of
  something, such as a velocity, is drawn as a gauge with its value beside it,
  and can also be dragged with the mouse. Where the values run below and above
  zero, a line on the gauge marks zero. One `Ctrl+Z` takes back every step you
  took on a gauge since the cursor came to it, and on the amount of a step,
  such as a note's Degree, an Arp's offset, a groove's cell or a draw's slot.
- `Space` turns a toggle on or off. On Arrange and a scene's page it plays
  the song or stops it.
- `N` renames what a page shows, such as a track on its page, or the row under
  the cursor in the sidebar's list.
- `Ctrl+N` makes a new one of what the cursor is on, such as a pattern in the
  sidebar's list or a scene on Arrange.
- `Bksp` clears a field, or deletes the item under the cursor. A deletion
  asks first where it takes more with it, such as a pattern clips play.
- `Tab` shows the next tab of a page or a dialog, and `Shift+Tab` the one
  before.
- `PgUp` and `PgDn` scroll a page or a dialog longer than its area.
- `ESC` closes a dialog, or shows the page shown before. It never quits.
- While a dialog or a list of choices is open, only its own keys work, with
  `Ctrl+T`, `F1` and the keys that change the type size.
- A dialog that only tells something, such as Cannot export, has an OK
  button, which `ENTER` also presses.
- `Home` moves the cursor to the first thing where the keys are, such as
  Arrange's upper-left corner, a page's first tab, the upper-left field of a
  page with none, the sidebar's first row or a pattern's first step.
- `J` jumps from a clip on Arrange to the notes it plays.
- `F1` lists the keys of the page shown, except the arrows and the letters and
  digits you type into a value. `F3` shows About. The list has four columns.
  GLOBAL, the keys that work on every page, fills the first two, and THIS
  SCREEN, the page's own keys, the other two, each sorted by name. Among a
  page's own are the keys that change its values: `[` and `]`, `Bksp`, and in
  a pattern's drawing `Space` and `ENTER`.
- `Ctrl+Z` undoes, and `Ctrl+Y` redoes. On a Mac, `Cmd+Z` and `Shift+Cmd+Z`
  do the same. One undo takes back a whole drag of a gauge. A gauge dragged
  back to where the drag began has the value it had, with nothing to undo.
- `Ctrl+T` stops every sound at once.
- `Ctrl++` and `Ctrl+-` make the type larger and smaller. The program starts
  with the size you last chose.
- The `Ctrl` keys of the top bar's buttons work on every page. A plain letter
  keeps its meaning on the page shown.

![Help over Arrange, listing the keys of every page and of Arrange](screenshots/keys_list.png)

A click puts the cursor on what it lands on. A double click opens it. A click
on a field of choices opens its picker. A right click on a field clears it,
as `Bksp` does. A click outside a dialog closes it, as `ESC` does. Hovering
over a button shows its name, and its key where pressing the key does the same.

The menu bar has File (Open…, Import MIDI, Save), Edit (Undo, Redo, Cut, Copy,
Paste and Delete), Window and Help. On a Mac, `Cmd+N` starts a new set and `Cmd+Q`
quits.

## Screen Map

An arrow's label says how the page opens. `ESC` shows the page shown before,
and the llama or `Ctrl+A` shows Arrange. From a clip's page, the bar with the
llama also opens the clip's scene and track.

<!-- the map of screens, edited by hand -->
```mermaid
flowchart TD
    ArrangePage["Arrange"]
    GlobalWindow["Global"]
    SetPage["Settings: Set Info, Set Defaults, Song Info and Song Settings tabs"]
    ClipPage["Clip"]
    ScenePage["Scene"]
    TrackPage["Track"]
    PatternPage["Pattern"]
    ScalePage["Scale"]
    MixerPage["Mixer"]
    DrawPage["Draw"]
    GroovePage["Groove"]
    ArrangePage -- "the gear at the top, Ctrl+F" --> GlobalWindow
    ArrangePage -- "the eighth notes at the top or in the top left corner" --> SetPage
    ArrangePage -- "a clip" --> ClipPage
    ArrangePage -- "a scene's name" --> ScenePage
    ArrangePage -- "a track's header" --> TrackPage
    ArrangePage -- "Ctrl+P, a row of the sidebar" --> PatternPage
    ArrangePage -- "Ctrl+L, a row of the sidebar" --> ScalePage
    ArrangePage -- "Ctrl+M, a row of the sidebar" --> MixerPage
    ArrangePage -- "Ctrl+D, a row of the sidebar" --> DrawPage
    ArrangePage -- "Ctrl+R, a row of the sidebar" --> GroovePage
```
<!-- end of the map of screens -->

## Opening and Saving

| To | Do this |
| --- | --- |
| Save | Press `Ctrl+S`, or click Save, and press `ENTER`. |
| Save under another name | Press `Ctrl+S`, or click Save, type the name and press `ENTER`. |
| Open | Press `Ctrl+O`, or click Open…, and choose a set file, which ends in `.yml`. A set file dropped on llamatron also opens. |
| Start a new set | Click `+` at the top. |
| Export | Click Export, choose a kind and then a name or a folder ([Exporting](EXPORTING.md)). |
| Import a MIDI file | Press `Ctrl+I`, or click Import MIDI, and choose a file ending in `.mid` or `.midi`, or drop it on the window ([Importing](IMPORTING.md)). |

Each of these shows the folders and the files it can use, with the date each
was changed and its size. The line above the list names the folder shown.

| To | Do this |
| --- | --- |
| Choose a file | Go to it with Up and Down and press `ENTER`, or double click it. |
| Show another folder | Choose it in the list, or `..` for the folder above, and press `ENTER`. Or type its path in Name, such as `../exports/` or `~/Music`, and press `ENTER`. |
| Name a file in another folder | Type its whole path in Name, such as `~/Desktop/test.yml`. |
| Make a folder | Click New folder. |
| Leave without choosing | Press `ESC`, or click Cancel. |

Saving or exporting over another file asks first. Opening a set and quitting
ask first when there are unsaved changes, and starting a new set always asks.
All three lose the unsaved changes, so save first.

The demos are protected and cannot be saved over. Type another name to save a
copy. Protect any other set with Protected on the Set Info tab.

If another program changed the file since it was opened, saving asks first.
A file that cannot be opened is refused in a message at the bottom, and the
set already open stays.

## First Song

This section builds a short song with a melody and a kick drum, from a new
set.

### 1. Check Song Settings

Start `llamatron` with no file. Click the eighth notes in the top bar, or those
in Arrange's top left corner, and then the Song Settings tab, to open the song's
settings:

![A song's settings](screenshots/song_settings.png)

By default, a new song is 120 BPM in C major. The picture shows a demo's
song. Change the tempo with `[` and `]` on Tempo, or press `ENTER` and type a
number. Press `ESC` to go back to Arrange.

### 2. Melody

On Arrange, put the cursor on `scene-1`'s clip in the `main1` column,
`pattern-1`, and press `ENTER` to open it. The roll shows 16 steps, each a sixteenth note, and the
starter pattern's C on every beat. Each row is a note of the scale. `E3   3`
is the E in octave 3, which is the scale's third degree.

1. Move to step 3 and up to `E3`, and press `Space` to place a note.
2. Move to step 7 and to `D3`, and press `Space`.
3. Move to step 11 and to `G3`, and press `Space`.

`Space` on a note takes it away. A step with no note is a rest. A click on an
empty cell also places a note, and a right click takes one away. `]` makes a
note longer and `[` makes it shorter. `C` opens a window that makes a
chord of the note, and `ESC` closes it. Press `L`, or click Play at the top, to hear the pattern loop,
and `L` again to stop. [Patterns](PATTERNS.md) describes the page in full. Press `ESC`
to go back to Arrange.

### 3. Drum Pattern

Put the cursor on `scene-1`'s empty cell in the `drum1` column and press
`ENTER`. Choose `(new pattern)` with `ENTER`. A clip of a new blank kit
pattern goes in the cell, and the clip opens.
Each row is a voice of the kit, named at its left. Press
`Space` on steps 1, 5, 9 and 13 of the kick's row, or click them, to put a hit
on each. Press `ESC` to go back to Arrange.

### 4. Tracks

Tracks are across the top of Arrange and scenes are down the side. Melodic
tracks come first, then drum tracks.

1. Put the cursor on `main1`'s name and press `N`. Rename it `lead`.
2. Rename `drum1` to `drums` the same way.

To add a track, press `ENTER` on the `+` after the melodic or the drum tracks.
`I` on a track's name inserts a track after it. Change a track's sound on its
page, which its header opens ([Instruments](INSTRUMENTS.md)).

### 5. Scene Arrangement

Each cell can hold a clip, which plays a pattern.

1. Double click `scene-1`'s clip on `lead`, or press `ENTER` on it, to open
   the clip's page. Click Clip settings and set Repeat to 4 with `]`, so the
   melody plays four times. Press `ESC` twice, to close the window and then the
   page.
2. Open the clip on `drums` and its Clip settings the same way, put the cursor on
   Loop and press `Space` to turn it on, so the kick plays for the whole scene.
   Press `ESC` twice.

Arrange shows `×4` after a clip that repeats and `∞` after a clip that
loops. A scene lasts as long as its longest clip that does not loop
([Scene Length](SCENES.md#scene-length)).

To make a second section, press `Ctrl+C` on the scene's name to copy it, then
`Ctrl+V` to paste it, and change its clips. [Arrange](ARRANGE.md) describes the
page in full.

### 6. Playing, Saving and Exporting

On Arrange, put the cursor on the top left corner and press `Space`, or click
Play at the top. The song keeps playing
while it is edited, on any page. Press `Space` on Arrange again, or click Stop
on any page, to stop.

Press `Ctrl+S` and choose a name such as `songs/first.yml`.

To finish the song in a DAW, click Export at the top, choose Stems, a file for
each track, and then a folder ([Exporting](EXPORTING.md)).

The demos in `examples/learning/` are numbered in learning order, and
[About Demos](DEMOS.md) lists them.

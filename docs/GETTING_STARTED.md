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
another on the settings page. See [Audio Output](MODEL.md#audio-output). To play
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
scales, generators and grooves. Each song has its own tempo, scale,
groove, tracks, draws and scenes.

## Screen Layout

![Arrange, with the patterns listed in the sidebar](screenshots/arrange.png)

**The top bar.** From the left:

- The six sidebar mode buttons, Patterns, Scales, Mixers, Draws, Generators
  and Grooves, also chosen with `Ctrl+P`, `Ctrl+L`, `Ctrl+M`, `Ctrl+D`,
  `Ctrl+G` and `Ctrl+R`.
- `←A`, which goes back to Arrange from any page, also with `Ctrl+A`. It is
  lit while another page is shown.
- `←`, which goes back one page, as `ESC` does. It is dim where there is
  nothing to go back to.
- The set's file name. A set with no file yet shows `(unsaved set)`.
- Open…, Import MIDI, Save, File settings (the gear, `Ctrl+F`) and Export
  (`Ctrl+X`). Save is dim while everything is saved and lit once there are
  unsaved changes. A click on Save saves even while it is dim.
- The current song's name, which opens the song's settings. Its `▾` drops
  down the set's songs, to choose another or to add one with `+ Add`.
- The song wizard, `Ctrl+W`, which writes a whole new song from what you
  choose on its tabs, starting with a genre. While you choose, `Ctrl+Z` puts
  your last choice back and shows it, and `Ctrl+Y` makes it again. If you
  try another genre, which starts the choices again, one `Ctrl+Z` brings them
  all back. Its Form tab lists the song's sections: `Ctrl+N` adds one,
  `Ctrl+C` copies the one under the cursor, `M` and the arrows move it, `Bksp`
  deletes it, and `L` plays it over and over, as the song would. Apply, on
  its last tab, adds the song to the set, and `Ctrl+Z`
  then takes the whole song out again. Once you have chosen something, anything that would
  close the wizard before that, such as `ESC`, another song or quitting,
  asks first.
- The stripe, colored for the page shown.
- Play, Stop, and Silence, the red cross, which stops every sound at once.
  Play starts the song from any page. A click on Play while it is lit stops
  it.
- The paint roller, which changes the color of the display between green and
  blue, also with `Ctrl+K`.
- Help, the `?`, which lists the keys of the page shown and shows About.
- The power button, which is only a cosmetic simulation. It darkens the
  display as if the box were switched off, while the program runs on and
  nothing is lost. Any key or click switches it back on.
- The clock, which shows how long the song lasts, and where it is while it
  plays. While something loops, it shows `↻` and the name of what loops, such
  as `↻ verse`.

In a narrow window, parts of the top bar leave it until the rest fits. The
stripe leaves first, then the power button, the paint roller, `←A`,
`←`, File settings, the song's button, the song wizard and Import MIDI.
The keys of the buttons that leave still work.

**The sidebar.** The list of the mode chosen, such as the set's patterns, with
a search box over it and buttons under it. The heading over the list names
the mode after a small circle in the mode's color, such as red for Patterns.
A dim picture of the mode, such as a record for Grooves, is printed at the
foot of the list, behind its rows. In Patterns, the patterns of each group
are under the group's heading, which starts with `▾`. Click the `▾` to fold
the group, and the `▸` to open it again. Click a row, or press
`ENTER` on it, to open its page. Drag a pattern onto a cell of Arrange to put
a clip of it there. When the list holds more rows than fit, a thin track at
its right edge shows where the list stands, a block on the track marking the
rows in view.

**The page.** The path above the page names every page open, from Arrange to
the one shown, such as
`> Clip for (Track: chords, Scene: intro) > PATTERN: bounce`. A small
circle starts the path, in the color of the stripe on that page, or
black on Arrange. A llama, llamatron's mascot, stands for Arrange at the start of the path. The
llama and each underlined name are links: click one to go back to its page. `ESC` goes back
one page at a time along the path. A message at the right end of the path's
bar says what the last key or click did, or why it did nothing. A `|` stands
between the path and a message close to it. Where there is no room for all of
both, the message is cut short with `…`, and then the path, its earlier names
first. Point at either to read the whole of it. A page with tabs shows them
across its top. Listen and Stop buttons stand under a page that has something
to hear, such as a clip, a pattern, a scale or an instrument. Where a page
leaves room at its lower right, a dim picture of its kind is printed there
under the glass, with the kind's name in large type, such as a paperclip and
"Clip" on a clip's page. The picture never covers a field, and a page without
room shows none.

**The legend.** The foot of every page lists the page's own keys that act
where the cursor is, such as `L Loop` on a scene's name on Arrange. The keys
that work on every page, such as `Ctrl+S`, are left to Help. Click an entry to
give its command, as its key does.

## Basic Keys and Clicks

- The arrows move the cursor. Left from the page's left edge goes to the
  sidebar, and Right from the sidebar comes back. Up from the top of the page
  goes to the top bar's buttons, and Down from the bottom goes to the page's
  own buttons.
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
- `ESC` closes a dialog or goes back one page. It never quits.
- While a dialog or a list of choices is open, only its own keys work, with
  `Ctrl+T`, `F1` and the keys that change the type size.
- A dialog that only tells something, such as Cannot export, has an OK
  button, which `ENTER` also presses.
- `Home` moves the cursor to the first thing where the keys are, such as
  Arrange's upper-left corner, a page's first tab, the upper-left field of a
  page with none, the sidebar's first row or a pattern's first step.
- `J` jumps from a clip to its pattern.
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

An arrow's label says how the page opens. `ESC` goes back one page, and `←A`
or `Ctrl+A` goes back to Arrange.

<!-- the map of screens, edited by hand -->
```mermaid
flowchart TD
    ArrangePage["Arrange"]
    SetPage["Global/File Settings: Global, Set and Song tabs"]
    ClipPage["Clip"]
    ScenePage["Scene"]
    TrackPage["Track"]
    InstrumentPage["Instrument"]
    PatternPage["Pattern"]
    ScalePage["Scale"]
    MixerPage["Mixer"]
    DrawPage["Draw"]
    GeneratorPage["Generator"]
    GroovePage["Groove"]
    ArrangePage -- "the gear, Ctrl+F, the song's name" --> SetPage
    ArrangePage -- "a clip" --> ClipPage
    ArrangePage -- "a scene's name" --> ScenePage
    ArrangePage -- "a track's header, upper half" --> TrackPage
    ArrangePage -- "a track's header, lower half" --> InstrumentPage
    ArrangePage -- "J on a clip" --> PatternPage
    ClipPage -- "J, a pattern of its list" --> PatternPage
    ArrangePage -- "Ctrl+P, a row of the sidebar" --> PatternPage
    ArrangePage -- "Ctrl+L, a row of the sidebar" --> ScalePage
    ArrangePage -- "Ctrl+M, a row of the sidebar" --> MixerPage
    ArrangePage -- "Ctrl+D, a row of the sidebar" --> DrawPage
    ArrangePage -- "Ctrl+G, a row of the sidebar" --> GeneratorPage
    ArrangePage -- "Ctrl+R, a row of the sidebar" --> GroovePage
```
<!-- end of the map of screens -->

## Opening and Saving

| To | Do this |
| --- | --- |
| Save | Press `Ctrl+S`, or click Save. A new set asks where to save it. |
| Save under another name | Click the gear at the top and choose **Save As** on the Set tab. |
| Open | Press `Ctrl+O`, or click Open…, and choose a set file, which ends in `.yml`. The chooser starts in the folder of the set last opened, else in the folder llamatron was started from in a terminal. A set file dropped on llamatron also opens. |
| Start a new set | Click the gear at the top and choose **New** on the Set tab. |
| Export | Click Export, choose a kind and then a folder ([Exporting](EXPORTING.md)). |
| Import a MIDI file | Press `Ctrl+I`, or click Import MIDI, and choose a file ending in `.mid` or `.midi`, or drop it on the window ([Importing](IMPORTING.md)). |

Opening, starting a new set and quitting ask first when there are unsaved
changes.

The demos are protected and cannot be saved over. Saving one offers to save a
copy under another name. Protect any other set with the Protected setting on
the Set tab.

If another program changed the file since it was opened, saving asks first.
A file that cannot be opened is refused in the message above the page, and the
set already open stays.

## First Song

This section builds a short song with a melody and a kick drum, from a new
set.

### 1. Check Song Settings

Start `llamatron` with no file. Click the song's name, `song-1`, at the top,
or the gear in Arrange's top left corner, to open the song's settings:

![A song's settings](screenshots/song.png)

By default, a new song is 120 BPM in C major. The picture shows a demo's
song. Change the tempo with `[` and `]` on Tempo, or press `ENTER` and type a
number. Press `ESC` to go back to Arrange.

### 2. Melody

On Arrange, put the cursor on `scene-1`'s clip in the `main1` column,
`pattern-1`, and press `J` to open the pattern. Click the Roll tab, or press
`Tab` until it shows. The roll shows 16 steps, each a sixteenth note, and the
starter pattern's C on every beat. Each row is a note of the scale. `E3   3`
is the E in octave 3, which is the scale's third degree.

1. Move to step 3 and up to `E3`, and press `Space` to place a note.
2. Move to step 7 and to `D3`, and press `Space`.
3. Move to step 11 and to `G3`, and press `Space`.

`Space` on a note takes it away. A step with no note is a rest. A click on an
empty cell also places a note, and a right click takes one away. `]` makes a
note longer and `[` makes it shorter. `E` chooses how long new notes are.
Press `L`, or click Listen at the foot of the page, to hear the pattern loop,
and `L` again to stop. [Patterns](PATTERNS.md) describes the page in full. Press `ESC`
to go back to Arrange.

### 3. Drum Pattern

Put the cursor on `scene-1`'s empty cell in the `drum1` column and press
`ENTER`. Choose `(new pattern)` with `ENTER`. A clip of a new blank kit
pattern goes in the cell, and the pattern opens.
Click the Kit tab. Each row is a voice of the kit, named at its left. Press
`Space` on steps 1, 5, 9 and 13 of the kick's row, or click them, to put a hit
on each. Press `ESC` to go back to Arrange.

### 4. Tracks

Tracks are across the top of Arrange and scenes are down the side. Melodic
tracks come first, then drum tracks.

1. Put the cursor on `main1`'s name and press `N`. Rename it `lead`.
2. Rename `drum1` to `drums` the same way.

To add a track, press `ENTER` on the `+` after the melodic or the drum tracks.
`I` on a track's name inserts a track after it. Change a track's sound on its
Instrument page, which the lower half of its header opens
([Instruments](INSTRUMENTS.md)).

### 5. Scene Arrangement

Each cell can hold a clip, which plays a pattern.

1. Double click `scene-1`'s clip on `lead`, or press `ENTER` on it, to open
   the clip's page. On the Settings tab, set Repeat to 4 with `]`, so the
   melody plays four times. Press `ESC`.
2. Open the clip on `drums` the same way, put the cursor on Loop and press
   `Space` to turn it on, so the kick plays for the whole scene. Press `ESC`.

Arrange shows `×4` after a clip that repeats and `∞` after a clip that
loops. A scene lasts as long as its longest clip that does not loop
([Scene Length](SCENES.md#scene-length)).

To make a second section, press `C` on the scene's name to copy it, then
`V` to paste it, and change its clips. [Arrange](ARRANGE.md) describes the
page in full.

### 6. Playing, Saving and Exporting

On Arrange, put the cursor on the top left corner and press `Space`, or click
Play at the top. The song keeps playing
while it is edited, on any page. Press `Space` on Arrange again, or click Stop
on any page, to stop.

Press `Ctrl+S` and choose a name such as `songs/first.yml`.

To finish the song in a DAW, click Export at the top, choose Ableton Live set
and then a folder ([Exporting](EXPORTING.md)).

The demos in `examples/learning/` are numbered in learning order, and
[About Demos](DEMOS.md) lists them.

# Key Map

The keys of every page of llamatron's window, written by hand from the session's key table
(`src/session/src/commands/keys.rs`), the model's commands (`src/model/src/commands/command.rs`), each page's legend and
the window's key handling (`src/ux/src/window/`). The keys list (`F1`, Help's Keyboard Navigation tab) shows the keys
that act where the cursor is; this file lists them all. Where it and the code differ, the code is right and this file
is fixed.

## Everywhere

- `Ctrl+S`, `Cmd+S` Save · `Ctrl+O`, `Cmd+O` Open… · `Ctrl+I`, `Cmd+I` Import MIDI · `Cmd+N` New Set · `Cmd+Q` Quit
- `Ctrl+Z`, `Cmd+Z` Undo · `Ctrl+Y`, `Shift+Cmd+Z` Redo: the set's changes, on every page and in a window
  of settings (Chord, Keyswitch Map, Patterns), but not while a slot's name is typed; in the Import MIDI dialog, the
  choices made there; in any other dialog, nothing
- `Ctrl+N` Add: a new one of what the cursor is on, wherever a person can make one (the sidebar's list, a page's list,
  the windows Songs and Patterns, Arrange); `Cmd+N` is New Set
- `Ctrl+C` Copy, on Arrange, in the sidebar's list, in the windows Songs and Patterns and on the page of the thing copied · `Ctrl+X`
  Cut and `Ctrl+V` Paste, on Arrange · `Bksp` Delete: each where the cursor is on something it acts on (in a text box,
  they are the box's own)
- `F1`, `Shift+Cmd+/` Help (the keys list) · `F3` About
- `Ctrl+T` Silence · `Ctrl++`, `Cmd++` Larger Type · `Ctrl+-`, `Cmd+-` Smaller Type
- `ESC` Back: closes the topmost dialog or picker, else shows the page shown before, each page once, Arrange at the end;
  never quits; it is the first entry of the legend, where it can be clicked: `ESC Back` on a page, `ESC Close` while a
  window, a dialog or a dropdown is open
- `Home` Home, wherever no dialog is open: the cursor to the first thing of the region the keys are in, its topmost
  (the song's square on Arrange; the first field over a page's tabs, as Engine on a track's page; else its first tab, shown;
  else the leftmost field of its topmost row, or its first row; the sidebar's first row, a bar's first button, the llama on
  the context bar); in a pattern's drawing or a page of steps of its own, the first step
- `J` Jump: from a clip on Arrange to its page, in the notes of its first pattern
- `Ctrl+P` the window Patterns, opened or closed
- The sidebar's modes, wherever no dialog is open: `Ctrl+L` Scales · `Ctrl+M` Mixers · `Ctrl+D`
  Draws · `Ctrl+R` Grooves (a plain or Shift letter keeps its page's meaning; the digits choose
  no mode); while the page shows a row's page, the item last opened from the list chosen shows in its place, else the
  list's first
- Wherever no dialog is open: `Ctrl+A` Back to Arrange, as a click on the llama does ·
  `Ctrl+F` the window Global, opened or closed (the gear in the top bar) ·
  `Ctrl+E` Export (the top bar's button); and `Ctrl+K` the next glass color (the paint roller) everywhere;
  a button's tooltip names its key where pressing the key does what the button does, such as "Patterns (Ctrl+P)";
  under a pattern's page Delete says "Delete" alone, since `Bksp` clears a note there, and under the sidebar's list
  "Delete (Bksp)" while the keys are on the list
- `Space` Play (Arrange, a scene's page), or Stop while something plays · `L` Listen (a clip's, a pattern's, a scale's
  page, a track's page) in place of the song where it plays, or Stop while a Listen plays; the Play button
  plays what the page shows, the song on Arrange, the song from its scene on a scene's page, and what `L` plays on a
  page that `L` plays; a click on it while it is lit also stops it
- Buttons with no key: the eighth notes in the top bar, which open and close the window Song; the song's name beside them, which
  opens and closes the window Songs; Power; a thing's
  place on the context bar, Recording and Audition, the square `L` that shows and hides the legend

## Regions

- The page: Left from its left edge goes to the sidebar's list while one is open; Up from its
  top to the context bar; Down from its bottom to the page's own buttons (Copy and Delete), where it has any. A
  track's page has the track's own settings on its first line (Mute, Name, Groove, Accent, Velocity): Up from Engine,
  Type or Preset goes to them and Down comes back, Left and Right go along them. At the right of Engine, Type and
  Preset it has two rows of buttons (MIDI CCs, Chords, Arp; Style, Timing, Keyswitch map, and Preview words
  for a Speech instrument): Right from Preset goes to the first, Left from the first of a row back to Preset, Left and
  Right along a row, Up and Down from one row to the other, Up from the upper row to Velocity, Down from the lower row
  to the tiles, and `Space`, `ENTER` or a click opens the window of the button. A scene's page has one row of buttons at the
  top right (Fades, Reset Draws) over the scene's settings, and opens with the cursor on Name: `ENTER` or a click opens
  the window of the button. `Space` plays the song from the scene everywhere on the page but on the switch Launch
  together, which it flips.
- The context bar, under the top bar (the llama, the places of the page's scene, track, clip and pattern, and at its
  right end Recording over Audition and the square `?` over the square `L`): Left and Right move, Up and Down go from one
  button of such a pair to the other, `ENTER` shows the thing's page or presses the button, which steps Recording or turns
  Audition on or off, Up goes to the top bar, Down to the page.
- The sidebar's list, from the top: the search box, the list, the foot's buttons. Up and Down step between them,
  passing a list of no rows; Right goes to the page; `[` and `]` the previous and next mode.
- The top bar: Left and Right move, stopping at its ends, `ENTER` presses, on a mode's button opening its list or closing
  it, Down goes to the context bar.
- A bar of buttons: Left and Right move, `ENTER` presses. A click on the black case round the glass, or on the strip of
  the top bar or of the context bar between the case and its buttons, presses the button beside it, and a click on the case
  does nothing beside the page.

## Arrange

- **corner** (the song's square: a play triangle, the song's name and its tempo, and eighth notes): `ENTER` the window
  Song · `Space` play from the first scene ·
  `L` Loop the song
  · `N` Rename song · `F` Fracture
- **track's name**: `ENTER` the track's page · `I` Insert track, `Ctrl+N` the same · `N` Rename track · `M` Mute · `S` Solo · `Ctrl+C`,
  `Ctrl+X`, `Ctrl+V`, `Bksp` · `Space` play from the first scene
- **`+` column after a group of tracks, on any row**: `ENTER` or `Ctrl+N` Add track (a drum group's asks Drum voice or Drum kit)
- **scene's name**: `ENTER` the scene's page · `Space` play from this scene · `L` Loop the scene's clips · `I` Insert
  scene, `Ctrl+N` the same · `N` Rename scene · `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Bksp`
- **clip**: `ENTER` the clip's page · `Space` play the clip once on its own · `L` Loop the clip · `N` Rename clip · `J` · `M` Mute ·
  `S` Solo · `I` Insert scene, `Ctrl+N` the same · `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Bksp`
- **empty cell**: `ENTER` or `Ctrl+N` Add clip (the window Patterns with those of the track's kind; `Ctrl+N` in it
  makes a new blank one, whose clip's page opens) · `M`, `S` · `I` Insert scene · `Ctrl+V`
- **row after the scenes**: `ENTER` or `Ctrl+N` Add scene
- `F` Fracture on the corner, a track's name, a scene's name or a clip: the song's, the track's or the
  scene's clips, asking first, or the clip at once
- Anywhere, while something plays: `L` stops it, and loops nothing until pressed again
- Mouse: a click puts the cursor; a click on an empty cell where the cursor is does what `ENTER` does; a double click
  opens; a click on a scene's or a clip's play button plays it, or stops it while it plays; a click on the corner's play triangle plays the song from its first scene, or stops it while
  it plays, and one on its eighth notes opens the window Song; a scene's or a track's name dragged onto another of its kind moves it; a clip dragged onto an
  empty cell of a track of its kind moves there; a scale dragged onto a clip, a
  scene or the corner sets its Scale, and a groove dragged onto a scene, a track or the corner its Groove.
- `Bksp` Delete: a clip, a scene with no clips and a track with no clips at once, 3689 A; a scene or a track with
  clips, or a track that clips grab from, asks first, saying how many
- Not built: Scene view (`W`), the details view.

## Sidebar Lists

- `ENTER` opens the row's page · Up and Down move, after a click showing each row's page as they go · `Ctrl+N`
  (3404; in the search box, the box's own) or the foot's Add adds (a scale or a groove) · `N` Rename · `Ctrl+C` Copy ·
  `Bksp` Delete (an item nothing uses at once, 3456; one in use refused, listing its uses); after a deletion the list's
  cursor goes to the next row, else the row before, else, the list empty, the keys to the foot's Add · typing in the
  search box narrows the list
- Mixers and Draws: no Add, Rename, Copy or Delete
- The foot's buttons: Add (every mode that adds), Copy (every mode that copies), Delete; Copy and Delete act on, and are lit by, the list's row
  under its cursor, wherever the keys are
- A row's page, where its list copies it: a Copy button under the page, and `Ctrl+C` there, copy what the page shows as
  the list's `Ctrl+C` does, the page staying and the list's cursor going to the copy
- A page whose item can be deleted (a pattern's, a scale's, a groove's): a Delete button under the page deletes what
  the page shows, as the list's `Bksp` does; the page's buttons never act on the sidebar's row,
  nor the foot's on the page's item (3439)

## Settings Pages

The pages of fields: the window Global's tabs Audio and MIDI, and the window Song's tabs Set and Song (MIDI keys on both
play a piano through FluidSynth, else Basic, writing nothing), a track's and a scene's page, a clip's Settings, a scale's, a draw's and a mixer's page, and the
windows that a track's, a scene's, a clip's and a pattern's page open.

- Up and Down pick a field; Left and Right move along a line, then to the column beside it
- `Tab` and `Shift+Tab` Next tab: the tab after and before, round past either end, on every page of more than one tab
- `PgDn` and `PgUp` Scroll: the page down and up by what its area shows, on every page while the keys are on it
- `[` and `]` step a value (Adjust); the steps of a gauge, and those through the presets of an instrument or of a
  Style's guitar, are one undo step until the cursor leaves the field or something else changes · digits type a
  number · `ENTER` types or opens a choice's picker · `Space` or `ENTER` flips a toggle · `Bksp` gives the setting back
  to its default or to the level above (Clear), or gives it the default that a new object copies (Default)
- `N` Rename, on a page that shows a name, on a track's page and on a scene's page: the box that names what the page shows, wherever its
  cursor is
- A click puts the cursor on a field; a click on a field of choices opens its picker; a right click does what `Bksp`
  does; a gauge drags, Shift moving it a tenth as far; a click on the switch in the heading of a box turns
  the box on or off. The cursor goes from a switch past the fields that it turns off, which are gray, and no key and
  no click changes them
- A clip's page has no tabs: the row of its patterns with the clip's buttons at the right, then the settings and the
  notes of the pattern chosen in the row, with the keys of Pattern Page. In the row, Left and Right go along each name, its count, and `+ Pattern` · on a name: `ENTER`
  shows its notes, `N` Rename, `Bksp` takes it out (never the last), `M` move pattern, where the clip plays
  another: Left and Right carry it, `ENTER` drops it, one undo step, `ESC` puts it back, no other key acting meanwhile but
  `Ctrl+T`, `F1` and the type size's, and a click but on a button or the legend drops it · on a count: `[`, `]` and
  digits, as on any number · `Ctrl+N`, or `ENTER` on `+ Pattern`, opens the window Patterns with those of the track's kind,
  where `ENTER` adds one and `Ctrl+N` a new one · `L` Listen loops the clip · Mouse: a click on a name shows its notes, and a double click renames it; a name dragged onto another takes
  its place, onto `+ Pattern` goes last, and over the chevron at an end of the row scrolls it
- The buttons at the right of a clip's patterns (Clip settings, Fades and the others), reached by Right from
  `+ Pattern`: `Space`, `ENTER` or a click opens the window of its settings
- A track's and a mixer's tiles: `Tab` and `Shift+Tab`, Left and Right, or a click choose one, whose settings
  Down enters; `ENTER` on a tile, or a click on the type at its right, opens the list of its types, `[` and `]` step the
  type, and `Bksp` puts back the one it starts with; where a part has tabs of its own, they are on the top line of its
  panel, and the same keys step through them between its tile and the next; Up from a track's tiles goes to
  Engine, Type and Preset above them, where `[` and `]` on Preset load the one before and after. Mouse: a click on the
  name of a group of settings, at the top of the panel, goes to the group's first setting
- A track's page and a mixer's: Mouse: an effect slot dragged by its tile onto another slot swaps places with it,
  each with its effect and settings; an empty slot does not drag

## Own Editors

A row of steps: a Timing part's steps and an Arp's offsets, each at the bottom of its box; a Style's bar, on a page of
its own that `ENTER` on its field opens; a groove's page, its cells; and the row of slots under a draw's settings, where
Down from Slots and a click on a slot go.

- Left and Right, `Home` and `End` move along the row. On a page the cells scroll sideways to show the cursor's. In a box,
  Left from the first step and Right from the last go to the box beside it
- `I` Insert step · `D` Remove step (never fewer than the row's fewest)
- The steps of `[` and `]` through an offset, a slot or a groove's amount are one undo step until the cursor leaves the
  cell or something else changes
- Switches: `Space` or `ENTER` flips · offsets: digits type a number, positive unless `-` is typed first, `-` after them
  turns its sign, `[` and `]` step it, `ENTER` or a double click asks it in a box, `Bksp` clears · a bar: `[` and `]`
  step a cell's stroke, `Space` or `ENTER` accents it, `S` Cell length (after the last the first), `R` Ready-made bar (a
  picker of the ready-made bars, the one chosen written whole)
- A draw's slots: as offsets, Insert step putting in an empty one
- A groove's cells: `[`, `]`, digits, `-` and `ENTER` as on offsets · `S` Cell length, after the
  longest the shortest · `Bksp` puts the cell length back · a factory groove takes no edit
- A track's page: `R` Reset part (the box the cursor is in: a part of the sound, an envelope, effect,
  modulator, route or drum, or Volume alone) ·
  `L` Listen to the clip or the pattern that the page was reached from, else to the instrument, or to the drum of a kit
  whose tile is chosen, once · `P` for a Speech instrument Preview words (a box of several lines, what the keys and `L`
  say) · on the GM sound's picker, `L` tries the sound under the cursor once (C
  major up and down in eighths from the C below middle C), `L` again, a move, a choice or `ESC` stopping it · `K`
  Keyswitch map (also its button): Up and Down move over the ten slots, Left and Right between a slot's name and
  note · `N` types the slot's name in a box (`ENTER` or `ESC` gives it to the slot) · `ENTER` opens the note picker on
  the slot (Left and Right a semitone, Up and Down an octave, `ENTER` takes, `ESC` closes) · `Bksp` empties the slot ·
  each change is written at once, as an undo step of its own; a click puts the cursor on a slot's name or note
- A scale's page: `L` Listen (the scale once, upward)

## Pattern Page

The page has no tabs: the pattern's fields (Steps, Step size, Step order, Time, Grouping; on the Roll also Chords from
and Compare with; Entry size, but not for a drum that rings out by itself; the button Words where a Speech instrument plays it, on which `ENTER`
or a click opens the box of its lines and `Bksp` puts the first words back), then the drawing, a Roll (melodic and drum
voice) or a Kit (drum kit). A clip's page has the same fields and drawing. Up and Down go from one line to the next, from
the uppermost to the context bar; `N` Rename, outside the Roll's and the Kit's own keys; Left from the drawing's first step to the sidebar. Down from the Roll's lowest row
goes into the box open under it, else to the buttons under the notes (Velocity, Timing, Keyswitch, CCs, Draws/Note, Draws/Vel, Advanced,
then Copy and Delete), and Up goes back; on such a button `Space`, `ENTER` or a click opens its box, or closes it, one box open at a
time. `Home`, `End` the first and last step; `PgUp`, `PgDn`
in the Roll an octave up and down, the rows on screen moving with the cursor; in the Kit the first voice from the top and
the lanes under the voices; elsewhere Scroll. In the Roll and the Kit the mouse
wheel, and the map at the right of the rows dragged or clicked, scroll the rows, the cursor staying; the next key that
moves the cursor shows its row again. A click on the whole pattern drawn small over the Roll or the Kit shows the steps there, and
a drag on it scrolls them; the cursor stays, and the next key that moves it shows its step again. On Chords from `ENTER` or a click
opens the list, and on Compare with the window Patterns; `[` and `]` step, and `Bksp` chooses none.

- Every drawing: `M` Manipulate · `O` Load over (the window Patterns with the others of its kind) · `L` Listen · `I` Insert step (before the cursor's) · `D` Remove step
  (never the last step)
- Every drawing while Listen plays: the view follows the play head; where that leaves the cursor off screen, Left puts
  it on the play head's step (the first step once Listen has stopped) and Right scrolls the view to it, the view then
  following the play head again while Listen plays
- **Roll**: arrows move · `Space` or `ENTER` puts a note of the entry size, heard once (while Listen plays, from its
  next time round), or takes the note away · `Bksp` erases · `[`, `]` shorten, lengthen the note by a step, or one
  inside a step to a half and a quarter of it, not under 1/64, the steps one undo step until the cursor leaves the
  note or something else changes · `X` Split · `S` Sharp, `F` Flat, either on a note that
  already is natural again, the cursor going with the note · `G` Glide, `A` Accent, each turned on or off · `1` to `9` set the note's Ratchet, how many times it
  repeats, each key an undo step · `C` Chord (the window of the note under the cursor, one put there first where there
  is none, which stays as the window closes). Mouse: a click on an empty cell puts a note, a drag from it
  draws one as long as the drag; a right click erases; a note dragged moves or stretches. On a drum voice pattern no `C`; where the drum of a drum voice pattern rings out on its own, no `[`, `]`, `X`,
  drawing by a drag or stretching, each note one step long.
- **A box under the Roll's notes**, by row: digits type a number; `[`, `]` step, the steps one undo step until the cursor
  leaves the cell or something else changes; `Bksp` clears, and on Velocity gives the Default velocity; a toggle or a
  keyswitch slot: `Space` or `ENTER` flips; a row of choices: `Space` or `ENTER` steps on; a number: `ENTER` asks.
  Mouse: a click moves the cursor there, flips a toggle, steps a draw's Note+= or Vel+= on as `Space` does, and opens
  the picker of any other row of choices under the cell; a double click on a number does what `ENTER` does; a right
  click does what `Bksp` does.
- **Kit**: `Space` or `ENTER` puts a hit at the Default velocity or takes it · `[`, `]` softer, harder, the steps one undo
  step until the cursor leaves the hit or something else changes · `Bksp` erases · on the lanes: Accent `Space` or
  `ENTER` flips, putting an accented hit on a step with none; Velocity and Probability `Space` puts a hit on a step with
  none, `ENTER` asks the number (a velocity or a probability on a step with none putting a hit, `[` and `]` too);
  Velocity `Bksp` gives the Default velocity, and Probability `Bksp` clears · `H` Hear voice. Mouse: a click on an empty cell
  puts a hit, and one on a hit moves the cursor to it; a hit dragged moves to another step or voice, a whole drag one
  undo step; on a lane a click does what `Space` does and a double click what `ENTER` does; a right click does what
  `Bksp` does.
- The legend lists its keys in this order: `ESC`; `Space` and `ENTER`; the other keys that have a name, by the alphabet;
  the signs, such as `[]`; the digits, as `1-9`; the letters by the alphabet, a letter with `Ctrl` right after the letter alone
- A click on an entry of the legend at the foot presses its key, of two keys the one that goes on: Adjust steps up, Next
  tab goes on, Scroll goes down. An entry names only the keys that act where the cursor is: on a tension of a chord
  `Space Edit`, since `ENTER` closes the window there.

## Dialogs

- While a dialog, a dropdown or Help is open, only its own keys act, with `Ctrl+T` Silence, `F1` Help and the type
  size's keys; `L` listens where the dialog offers it, as the GM sound's picker does
- The legend at the foot lists these keys while one is open, in place of the page's (`ESC Close`, `Tab Next part`), and
  takes clicks as on a page; the question asked before quitting shows no legend
- `PgDn` and `PgUp` Scroll: the dialog down and up by what its area shows
- A picker: Up and Down move · `ENTER` or `Space` chooses · in one of 10 or more choices, letters, digits and
  `.[]/=+-#` type its search, shown on the line over its list, which narrows to the names that contain it, in every tab, `Bksp` taking the last away (not on
  the GM sound's picker, where `L` listens) · `ESC` or Cancel refuses; one opened as a
  dialog has OK and Cancel under its list; one in tabs (Manipulate's): Left and Right the tab before and after, stopping
  at either end, `Tab` and `Shift+Tab` the tab after and before, round past either end, as on Help, and a click on a tab
  shows it
- The window Songs: Up and Down move along the songs, then to `+ Song` · `ENTER` turns to the song, or on `+ Song` adds
  one · `Ctrl+N` adds a song · `N` renames · `Ctrl+C` copies · `Bksp` deletes, asking first, as a click on the row's
  `del` does · a click on a song turns to it · `ESC`, its X or a click outside it closes it
- The window Patterns (`Ctrl+P`), from the left: the list, under By Group and By Track, then the search box over the
  patterns. Left from the first pattern of a line goes to the list, Right from the list to the patterns, Up from the
  top line to the search box, Down or `ENTER` there back; Up from the list's first row goes to By Group and By Track,
  where Left and Right show the one or the other · on a pattern: `ENTER` opens it · `L` listens, and while it plays a
  move of the cursor plays the pattern it reaches · `N` Rename · `Ctrl+C` Copy · `Bksp` Delete (at once where no clip
  plays it, else asking first, Delete taking it out of its clips, a clip left with no pattern going) · `Ctrl+N` adds a
  melodic pattern by the name typed, in the group chosen · `Ctrl+J` adds an empty group by the name typed · on a
  group: `N` Rename · `Bksp` deletes it with its patterns, asking first · Mouse: a click on a row shows its patterns,
  a double click renames a group; on a pattern, a click on its triangle listens, a double click on its picture opens
  it and one on its name renames it; a pattern dragged onto a group's row joins the group, and onto `UNGROUPED` leaves
  its own · `ESC`, its X, `Ctrl+P` or a click outside it closes it. Opened to choose a pattern (from an empty cell,
  `+ Pattern`, Compare with or Load over) it has the same keys, but `ENTER` and a double click on a pattern use it there;
  `Ctrl+N` makes a new one and uses it, for an empty cell and for `+ Pattern` alone; and `Ctrl+P` opens every pattern in
  its place
- A question: Left and Right move between YES and NO, or, of one that deletes, Delete and Cancel · `ENTER` answers · `ESC` refuses
- The question before quitting, New Set or Open, and the one before a file is replaced: Left and Right move along its
  buttons · `ENTER` presses the one the cursor is on · `ESC` Cancel
- The dialog that chooses a file or a folder (Open, Save, Import MIDI, an export): typing goes to Name · Up and Down move
  along the rows · `ENTER` opens the folder chosen, shows the folder typed, or presses the main button · `Tab` and
  `Shift+Tab` move between Name and the buttons, Left and Right along the buttons · `ESC` Cancel
- A box to type in: typing · `ENTER` OK · `ESC` Cancel
- A box of several lines (a pattern's Words, the Description of the set and of a song): typing, `ENTER` a new line · `ESC` and
  a click outside it keep what is typed, the cursor staying on the field · `Tab` keeps what is typed, the cursor moving
  on to the next field · Cancel leaves the field as it was (3502 A)
- A notice, such as a titled refusal: `ENTER` or OK closes it · `ESC` closes it
- The Import MIDI dialog: Up and Down pick a setting, changed by a settings page's keys and clicks · `Ctrl+Z` puts the
  last setting changed there back, and `Ctrl+Y` changes it again, but not while the box of the song's name is open
- A window of settings (Chord, a clip's Fades, Global, Song, the Keyswitch Map): each change is applied at once · `ESC`, its X or a
  click outside it closes it and cancels nothing, and what is clicked does its own work, but for the button that opened
  it, which only closes it · Play and Stop leave it open
- Chord: arrows move along a list and between lists, and Down from a list's last row to the line of Omit, Bass and Bass
  Octave, which take a settings page's keys and clicks, Up going back · `Tab` the next list · `Space` flips a tension or
  opens a Borrow scale row · `ENTER` opens a Borrow scale row, else closes the window · in the fly-out, arrows move,
  Left or `ESC` close it, `ENTER` borrows · each change is an undo step of its own · an undo that takes its note away
  closes it
- Help: Left, Right, `Tab` and `Shift+Tab` change tab (Keyboard Navigation, About) · `ESC` or its X closes
- An export's progress: `ESC` or Cancel cancels the export, leaves no file and silences stuck notes as `Ctrl+T` does ·
  no other key acts on it, and a click outside it does nothing
- Any other dialog: a click outside it closes it as `ESC` does

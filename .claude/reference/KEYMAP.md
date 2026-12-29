# Key Map

The keys of every page of llamatron's window, written by hand from the session's key table
(`src/session/src/commands/keys.rs`), the model's commands (`src/model/src/commands/command.rs`), each page's legend and
the window's key handling (`src/ux/src/window/`). The keys list (`F1`, Help's Keyboard Navigation tab) shows the keys
that act where the cursor is; this file lists them all. Where it and the code differ, the code is right and this file
is fixed.

## Everywhere

- `Ctrl+S`, `Cmd+S` Save · `Ctrl+O`, `Cmd+O` Open… · `Ctrl+I`, `Cmd+I` Import MIDI · `Cmd+N` New set · `Cmd+Q` Quit
- `Ctrl+Z`, `Cmd+Z` Undo · `Ctrl+Y`, `Shift+Cmd+Z` Redo: the set's changes, on every page but the song wizard's; in
  the wizard and in the Import MIDI dialog, the choices made there; in any other dialog, nothing
- `Ctrl+N` Add: a new one of what the cursor is on, wherever a person can make one (the sidebar's list, a page's list,
  the songs' dropdown, Arrange); `Cmd+N` is New set
- `Ctrl+C` Copy, in the sidebar's list, in the songs' dropdown and on the page of the thing copied; `C` on Arrange (in a
  text box, `Ctrl+C` is the box's own)
- `X` Cut · `V` Paste · `Bksp` Delete, where the cursor is on something they act on (a page's own key of the same letter
  comes first)
- `F1`, `Shift+Cmd+/` Help (the keys list) · `F3` About
- `Ctrl+T` Silence · `Ctrl++`, `Cmd++` Larger Type · `Ctrl+-`, `Cmd+-` Smaller Type
- `ESC` Back: closes the topmost dialog or picker, else goes back one page; never quits
- `Home` Home, wherever no dialog is open: the cursor to the first thing of the region the keys are in, its topmost
  (Arrange's corner; a page's first side, shown, as Track on a track's page; else its first tab, shown; else the
  leftmost field of its topmost row, or its first row; the sidebar's first row, a bar's first button, the first mode
  icon); in a pattern's drawing or a page of steps of its own, the first step
- `J` Jump: from a clip on Arrange to its pattern (to the clip's page where it plays several); from a clip's page to
  the pattern under the cursor in its list, else its first
- The sidebar's modes, wherever no dialog is open: `Ctrl+P` Patterns · `Ctrl+L` Scales · `Ctrl+M` Mixers · `Ctrl+D`
  Draws · `Ctrl+G` Generators · `Ctrl+R` Grooves (a plain or Shift letter keeps its page's meaning; the digits choose
  no mode)
- The top bar's buttons, wherever no dialog is open: `Ctrl+A` Back to Arrange · `ESC` Back (`←`) ·
  `Ctrl+F` File settings (the gear) ·
  `Ctrl+X` Export · `Ctrl+W` Song wizard; and `Ctrl+K` the next glass color (the paint roller) everywhere;
  a button's tooltip names its key where pressing the key does what the button does, such as "Patterns (Ctrl+P)";
  under a pattern's page Delete says "Delete" alone, since `Bksp` clears a note there, and under the sidebar's list
  "Delete (Bksp)" while the keys are on the list
- `Space` Play (Arrange, a scene's page), or Stop while something plays; the Play button on every page, from the first
  scene on any other · `L` Listen (a clip's, a pattern's, a scale's page, a track's Instrument page) in place of the
  song where it plays, or Stop while a Listen plays; the Listen button stands under those pages, and Play alone in the
  top bar; a click on the Play or Listen button while it is lit also stops it
- Buttons with no key: Song settings (the song's name), the songs' dropdown (`▾`), Power

## Regions

- The page: Left from its left edge goes to the sidebar; Up from its top to the top bar's buttons; Down from its
  bottom to the page's own buttons (the Set tab's New, Open…, Save, Save As, Copy, Listen and Stop). On an instrument's
  page they are at the top: Right from Preset goes to them, Left from the first back, Down to the tiles.
- The sidebar, from the top: its mode icons (reached by Up), the search box, the list, the foot's buttons. Up and Down
  step between them, passing a list of no rows; Right from the list goes to the page.
- The mode icons: Left and Right move, `ENTER` or `Space` chooses, `[` and `]` the previous and next mode, Down goes to
  the list, Right from the last goes to the top bar.
- A bar of buttons: Left and Right move, `ENTER` presses.

## Arrange

- **corner** (the gear, the song's name and its tempo): `ENTER` song settings · `Space` play from the first scene ·
  `L` Loop the song
  · `F` Fracture
- **track's name**: `ENTER` the track's page · `I` Insert track, `Ctrl+N` the same · `N` Rename track · `M` Mute · `S` Solo · `C`, `X`,
  `V`, `Bksp` · `Space` play from the first scene
- **`+` column after a group of tracks, on any row**: `ENTER` or `Ctrl+N` Add track (a drum group's asks Drum voice or Drum kit)
- **scene's name**: `ENTER` the scene's page · `Space` play from this scene · `L` Loop the scene's clips · `I` Insert
  scene, `Ctrl+N` the same · `N` Rename scene · `C`, `X`, `V`, `Bksp`
- **clip**: `ENTER` the clip's page · `Space` play the clip once on its own · `L` Loop the clip · `J` · `M` Mute ·
  `S` Solo · `I` Insert scene, `Ctrl+N` the same · `C`, `X`, `V`, `Bksp`
- **empty cell**: `ENTER` or `Ctrl+N` Add clip (a picker: a new blank pattern first, then the track's kind's; a new
  one's page opens) · `M`, `S` · `I` Insert scene · `V`
- **row after the scenes**: `ENTER` or `Ctrl+N` Add scene
- `F` Fracture on the corner, a track's name (either half), a scene's name or a clip: the song's, the track's or the
  scene's clips, asking first, or the clip at once
- Anywhere, while something plays: `L` stops it, and loops nothing until pressed again
- Mouse: a click puts the cursor; a double click opens; a click on a scene's or a clip's play button plays it, or
  stops it while it plays; a scene's or a track's name dragged onto another of its kind moves it; a clip dragged onto an
  empty cell of a track of its kind moves there; a pattern dragged
  from the sidebar onto a cell puts a clip of it there or has the cell's clip play it; a scale dragged onto a clip, a
  scene or the corner sets its Scale, and a groove dragged onto a scene, a track or the corner its Groove.
- `Bksp` Delete: a clip, a scene with no clips and a track with no clips at once, 3689 A; a scene or a track with
  clips, or a track that clips grab from, asks first, saying how many
- Not built: Scene view (`W`), the details view.

## Sidebar Lists

- `ENTER` opens the row's page · Up and Down move, after a click showing each row's page as they go · `Ctrl+N`
  (3404; in the search box, the box's own) or the foot's Add adds (Patterns: a melodic pattern by the name typed, in no group; Scales: a scale; Grooves: a
  groove; Generators: a generator of the kind chosen) · `N` Rename · `Ctrl+C` Copy · `Bksp` Delete (an item nothing uses
  at once, 3456; a pattern clips play asks first, its second line `Used in N clips`, YES taking it out of them, a clip
  left with no pattern going, 3455 A; a generator in use asks the same way, such as `Used in 2 tracks and 3 clips`,
  YES taking it out of them, 3690 A; anything else
  in use refused, listing its uses); after a deletion the list's cursor goes to the next row, else the row before,
  else, the list empty, the keys to the foot's Add · typing in the search box narrows the list
- Patterns: `Ctrl+J` Add Group (an empty group by the name typed, the cursor then on its heading, the
  pattern under the cursor left in its own; a name another group has refused, and `ungrouped`, "the name
  (ungrouped) is reserved", 3403 A) · on a group's heading in the
  list, `Space` or `ENTER` open/close, as a click on its `▾` or `▸` mark does, `N` Rename group, as a double click on
  its name does (a click on the name only moves the cursor there), `Bksp` Delete group (asks `DELETE Pattern Group
  (name)?`, warning `Warning: patterns are used in N clips` where clips play them; YES deletes every pattern of the
  group, taking each out of its clips); a pattern dragged onto a group's heading, folded or
  open, or among its patterns joins that group, and under `ungrouped` leaves its own, the heading outlined heavy while
  it is carried
- Mixers and Draws: no Add, Rename, Copy or Delete
- The foot's buttons: Add (every mode that adds), Copy (every mode that copies, dimmed on a row that cannot be
  copied, such as a group's heading), Add Group (Patterns), Delete; Copy and Delete act on, and are lit by, the list's row
  under its cursor, wherever the keys are
- A row's page, where its list copies it: a Copy button under the page, and `Ctrl+C` there, copy what the page shows as
  the list's `Ctrl+C` does, the page staying and the list's cursor going to the copy
- A page whose item can be deleted (a pattern's, a scale's, a groove's, a generator's, the Song tab's song): a Delete
  button under the page deletes what the page shows, as the list's `Bksp` does (the song always asking first); the
  page's buttons never act on the sidebar's row,
  nor the foot's on the page's item (3439)

## Settings Pages

The pages of fields: the Global/File Settings page's Global, Set and Song tabs (MIDI keys there play a piano through
FluidSynth, else Basic, writing nothing), a track's, a scene's and a clip's tabs, an instrument's
tabs, a scale's, a draw's and a mixer's page, a pattern's Details tab.

- Up and Down pick a field; Left and Right move along a line, then to the column beside it
- `Tab` and `Shift+Tab` Next tab: the tab after and before, round past either end, on every page of more than one tab
- `PgDn` and `PgUp` Scroll: the page down and up by what its area shows, on every page while the keys are on it
- `[` and `]` step a value (adjust); the steps of a gauge, and those through the presets of an instrument or of an
  Accompaniment's guitar, are one undo step until the cursor leaves the field or something else changes · digits type a
  number · `ENTER` types or opens a choice's picker · `Space` or `ENTER` flips a toggle · `Bksp` gives the setting back
  to its default or to the level above (clear)
- `N` Rename, on a page that shows a name: the box that names what the page shows, wherever its cursor is
- A click puts the cursor on a field; a click on a field of choices opens its picker; a right click does what `Bksp`
  does; a gauge drags, Shift moving it a tenth as far; a click on the square after a generator's tab's name switches the
  generator on or off
- A clip's patterns, the first column of its Settings tab: Left and Right move between the list and the settings ·
  `ENTER` or `J` opens the pattern · `Ctrl+N` or `ENTER` on `+ Add` adds an existing pattern of
  the track's kind or a new one · `Bksp` takes it out (never the last) · `M` move pattern, where the clip plays
  another: Up and Down carry it, `ENTER` drops it, one undo step, `ESC` puts it back, no other key acting meanwhile but
  `Ctrl+T`, `F1` and the type size's, and a click but on a button or the legend drops it · `L` Listen ·
  Mouse: a pattern dragged from the sidebar onto a row goes in at its place, onto `+ Add` last; a row dragged
  onto another takes its place, onto `+ Add` goes last
- An instrument's and a mixer's tiles: `Tab` and `Shift+Tab`, Left and Right, or a click choose one, whose settings
  Down enters; `ENTER` on a tile, or a click on the type at its right, opens the list of its types, `[` and `]` step the
  type, and `Bksp` puts back the one it starts with; where a part has tabs of its own, they are on the top line of its
  panel, and the same keys step through them between its tile and the next; Up from an instrument's tiles goes to Engine, Type and Preset above them,
  where `[` and `]` on Preset load the one before and after. Mouse: a click on the name of a group of settings, at the
  top of the panel, goes to the group's first setting
- An instrument's page and a mixer's: Mouse: an effect slot dragged by its tile onto another slot swaps places with it,
  each with its effect and settings; an empty slot does not drag

## The Song Wizard

Its page's tabs, Genre, Form, Band, Composition and Apply, are pages of fields, with a settings page's keys.

- `Ctrl+W` opens it, or brings it back where it is open under another page
- `N` types the song's name, on any tab
- `Bksp` gives a field back to the subgenre
- `Ctrl+Z` puts the last choice back, another genre or subgenre with all the choices it replaced, and `Ctrl+Y` makes it
  again, the cursor going to the field that changed, on its tab; the set never changes, and with no choice left to put
  back or make again Undo or Redo is dim and does nothing. The steps go when the wizard closes; after Apply, `Ctrl+Z`
  takes the song out of the set
- The Apply tab's Apply button adds the song and shows Arrange on it
- `ESC`, Back to Arrange, or a click on another part of the path closes it
- Where anything was chosen, whatever would close it asks first: the ways above, a page open under it opened again,
  another song, `+ Add` in the songs' dropdown, Import MIDI's Import, another set, a new set, and quitting. NO leaves
  everything as it was, and YES does what was asked for; a set with unsaved changes asks about those next

## Own Editors

A row of steps edited on a page of its own: a Timing part's steps, an Arp's offsets, an Accompaniment's bar and a
Chords generator's progression, opened by `ENTER` on their fields, a groove's page, its cells, and the row of slots
under a draw's settings, where Down from Conditions redraw and a click on a slot go.

- Left and Right, `Home` and `End` move along the row, the cells shown scrolling sideways to keep the cursor's in view
- `I` Insert step · `D` Remove step (never fewer than the row's fewest)
- The steps of `[` and `]` through an offset, a slot, a groove's amount or a chord's Degree are one undo step until the
  cursor leaves the cell or something else changes
- Switches: `Space` or `ENTER` flips · offsets: digits type a number, positive unless `-` is typed first, `-` after them
  turns its sign, `[` and `]` step it, `ENTER` or a double click asks it in a box, `Bksp` clears · a bar: `[` and `]`
  step a cell's stroke, `Space` or `ENTER` accents it, `S` Cell length (after the last the first), `R` Ready-made bar (a
  picker of the ready-made bars, the one chosen written whole)
- A draw's slots: as offsets, Insert step putting in an empty one
- A groove's cells: `[`, `]`, digits, `-` and `ENTER` as on offsets · `S` Cell length, after the
  longest the shortest · `Bksp` puts the cell length back · a factory groove takes no edit
- A Chords generator's progression (`ENTER` on Chords): Up and Down move between its lines (Degree, `#/b`, Quality,
  Tens., Scale, Inv.) · `[` and `]` step the part (the accidental and the inversion round, the rest stopping) ·
  digits type a degree or an inversion (`0` none) · `Space` steps the accidental, inversion, quality, tensions or scale on · `ENTER` on Quality,
  Tens. or Scale opens the Chord dialog on the chord · `Bksp` clears a part · `H` Pick progression (a picker of the
  named progressions in two tabs, Pop and rock and Blues, jazz, folk and more, the one chosen matched to the song's
  scale)
- More Generators tabs: `ENTER` opens the generator · `Ctrl+N` adds one of the set's · `Bksp` takes it out
- A track's Instrument page: `R` Reset part (the box the cursor is in: a part of the sound, an envelope, effect,
  modulator, route or drum, or Volume alone) ·
  `L` Listen through the preview pattern, or to the drum of a kit whose tile is chosen, once · `P` Preview pattern (the pattern editor on the instrument's own preview
  pattern, made the first time; `ESC` back), or for a Speech instrument Preview words (a box of several lines, what
  the keys and `L` say) · on the GM sound's picker, `L` tries the sound under the cursor once (C
  major up and down in eighths from the C below middle C), `L` again, a move, a choice or `ESC` stopping it · `K`
  Keyswitch map (also its button): Up and Down move over the ten slots and down to OK and Cancel, Left and Right
  between a slot's name and note or between the buttons · `N` types the slot's name in a box (`ENTER` takes it, `ESC`
  drops it) · `ENTER` opens the note picker on the slot (Left and Right a semitone, Up and Down an octave, `ENTER`
  takes, `ESC` closes) · `Bksp` empties the slot · OK writes the map, Cancel or `ESC` leaves it; a click puts the
  cursor on a slot's name or note
- A scale's page: `L` Listen (the scale once, upward)

## Pattern Page

Tabs: Roll and Grid (melodic and drum voice) or Kit (drum kit), then Details and Fades. `Tab` and `Shift+Tab` Next tab, as on
every page with tabs. Down from the tab goes to the pattern's fields over the drawing (Steps, Step size, Kind, Direction over
Time, Scale, Entry; on the Roll also Chords from and Compare with after Entry), each edited as on Details, and Down
from their lower row into the drawing; Up from the drawing's top goes to the fields, from their upper row to the tab;
Left from the drawing's first step to the sidebar. `Home`, `End` the first and last step; in the Grid `PgUp`, `PgDn` the
section before and after, the page scrolled to its heading;
in the Roll an octave up and down, the rows on screen moving with the cursor; in the Kit the first voice from the top and
the lanes under the voices; elsewhere Scroll. In the Roll and the Kit the mouse
wheel, and the bar at the right of the rows dragged or clicked, scroll the rows, the cursor staying; the next key that
moves the cursor shows its row again. A click on the whole pattern drawn small over the Roll shows the steps there, and
a drag on it scrolls them; the cursor stays, and the next key that moves it shows its step again. On Chords from and
Compare with `ENTER` or a click opens the list, `[` and `]` step, and `Bksp` gives the one it starts on; a pattern
dragged from the sidebar onto Compare with is chosen.

- Every drawing: `S` Size · `M` Manipulate · `O` Load over · `L` Listen
- Every drawing while Listen plays: the view follows the play head; where that leaves the cursor off screen, Left puts
  it on the play head's step (the first step once Listen has stopped) and Right scrolls the view to it, the view then
  following the play head again while Listen plays
- **Roll**: arrows move · `Space` or `ENTER` puts a note of the entry size, heard once (while Listen plays, from its
  next time round), or takes the note away · `Bksp` erases · `[`, `]` shorten, lengthen the note by a step, the
  steps one undo step until the cursor leaves the note or something else changes · `X` Split · `.` sharp/flat · `G`
  Grab · `E` Entry size · `H` Chord dialog (a note put first where there is none) · `K` Keyswitch dialog. Mouse:
  a click on an empty cell puts a note, a drag from it draws one as long as the drag; a double click on a note opens
  its Chord dialog; a right click erases; a note dragged moves or stretches. On a drum voice pattern no `H`; where its
  drum's hit rings out on its own, no `[`, `]`, `X`, `E`, drawing by a drag or stretching, each note one step long.
- **Grid**: `I` Insert step · `D` Remove step (never the last step; on a drum's Note row `D` types its note, and Remove
  step is the button's alone) ·
  on a heading, `Space` or `ENTER` open/close · by row: digits type a number; `[`, `]` step; `Bksp` clears; Degree:
  `Space` puts or takes a note, `ENTER` asks the number, and the steps of `[` and `]` are one undo step until the
  cursor leaves the cell or something else changes; a drum's Note: `A` to `G` type the note, `Space` or `ENTER` on
  an empty step a C; Octave: `ENTER` asks; a toggle or a
  keyswitch slot: `Space` or `ENTER` flips; a row of choices: `Space` or `ENTER` steps on, and on Inversion a digit chooses (`0` none); Chord and a condition:
  `Space` steps on, `ENTER` chooses (the Chord dialog); Gate and a number: `ENTER` asks. Mouse: a click moves the
  cursor, and on the cell the cursor is on flips a toggle or steps a row of choices; a double click does what `ENTER`
  does, a row of choices opening a picker; a right click does what `Bksp` does; a click at a height of the Degree
  gauge puts the step's note at that degree, a drag up and down from it following the pointer.
- **Kit**: `Space` or `ENTER` puts a hit at the Default velocity or takes it · `[`, `]` softer, harder (a hit at the
  Default velocity from the velocity last stepped to), the steps one undo step until the cursor leaves the hit or
  something else changes · `Bksp` erases · on the lanes: Accent `Space` or `ENTER` flips,
  putting an accented hit on a step with none; Velocity and Chance `Space` puts a hit on a step with none, `ENTER`
  asks the number (a velocity or a chance on a step with none putting a hit, `[` and `]` too); Chance `Bksp` clears · `H` Hear voice · `I` Instrument (the instrument's Instrument page). Mouse: a click does what `Space`
  does, a double click what `ENTER` does, a right click what `Bksp` does.
- A click on an entry of the legend at the foot gives its command, one of two keys the second's: Adjust steps up, Next
  tab goes on, Scroll goes down.

## Dialogs

- While a dialog, a dropdown or Help is open, only its own keys act, with `Ctrl+T` Silence, `F1` Help and the type
  size's keys; `L` listens where the dialog offers it, as the GM sound's picker does
- `PgDn` and `PgUp` Scroll: the dialog down and up by what its area shows
- A picker: Up and Down move · `ENTER` or `Space` chooses · in one of 10 or more choices, letters, digits and
  `.[]/=+-#` type its search, shown on the line over its list, which narrows to the names that contain it, in every tab, `Bksp` taking the last away (not in
  the songs' dropdown, where `N` and `Bksp` rename and delete a song, nor on the GM sound's picker, where `L`
  listens) · `ESC` or Cancel refuses; one opened as a
  dialog has OK and Cancel under its list; one in tabs (Manipulate's): Left and Right the tab before and after, stopping
  at either end, `Tab` and `Shift+Tab` the tab after and before, round past either end, as on Help, and a click on a tab
  shows it
- A question: Left and Right move between YES and NO · `ENTER` answers · `ESC` refuses
- A box to type in: typing · `ENTER` OK · `ESC` Cancel
- A box of several lines (a pattern's Words, the Description of the set and of a song): typing, `ENTER` a new line · `ESC` and
  a click outside it keep what is typed, the cursor staying on the field · `Tab` keeps what is typed, the cursor moving
  on to the next field · Cancel leaves the field as it was (3502 A)
- A notice, such as a titled refusal: `ENTER` or OK closes it · `ESC` closes it
- The Import MIDI dialog: Up and Down pick a setting, changed by a settings page's keys and clicks · `Ctrl+Z` puts the
  last setting changed there back, and `Ctrl+Y` changes it again, but not while the box of the song's name is open
- The Chord dialog: arrows move along a list and between lists · `Tab` the next list · `Space` flips a tension or
  opens a Borrow scale row · `ENTER` opens a Borrow scale row, else chooses · in the fly-out, arrows move, Left or `ESC`
  close it, `ENTER` borrows · OK keeps the chord, Cancel or `ESC` puts it back
- The Keyswitch dialog: Up and Down move · `Space` or a digit flips a slot · `ENTER` or OK writes the slots · `ESC` or
  Cancel leaves the step as it was
- Help: Left, Right, `Tab` and `Shift+Tab` change tab (Keyboard Navigation, About) · `ESC` or its X closes
- An export's progress: `ESC` or Cancel cancels the export, leaves no file and silences stuck notes as `Ctrl+T` does ·
  no other key acts on it, and a click outside it does nothing
- Any other dialog: a click outside it closes it as `ESC` does

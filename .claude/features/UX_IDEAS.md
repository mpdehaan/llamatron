# UX Ideas

Wanted changes to how the tracker looks and is used; a convention an idea sets for every page goes into
`.claude/rules/UX.md` once built, and what one page does stays in its code, tests and documents.
The rules every ideas file follows are in `.claude/rules/COMMUNICATION.md`, "The ideas files and the queue".

- UX-1 **New names without a dash**: every kind of object the tracker names counts its new ones with no dash, as tracks do
  (`main1`, `drum1`): `pattern1`, `scene1`, `scale1` and the rest, to save room on screen; the naming rule, the new set
  and every place a name is made follow.
- UX-3 **A line at the foot of every major editor** saying what the tab or section under the cursor does.
- UX-4 **Holding `[` or `]`** on a stepped field, such as the synths' gauges, speeds up as it is held.
- UX-5 **Muted scenes** change color on Arrange (which color and where, asked first: a new allowance of color).
- UX-6 **The wording of everything shown**: A discussion first, then an audit of every string. No "you" or "your"; "allow", never
  "let"; formal throughout; Claude answering as a professor of English who designs applications for business professionals,
  with its own rules to recommend; the tests' labels of choices in scope.
- UX-8 **A dialog of buttons only** shows no legend of keys.
- UX-10 **The keys audit**: Letter clashes, `Bksp`'s words echoing the value it brings back, "move" for every cursor motion.
- UX-11 **"Notes & Octaves" to "Octaves & Steps"**, and the track's Notes column to "Pitch".
- UX-12 **The keyswitch map** on the Instruments page: Note and Octave as ordinary rows, no keyboard drawing, no second dialog;
  each entry shows its type, Note or MIDI CC, and a MIDI CC entry its CC number and value in place of a note (OTH-91).
- UX-13 **The on-screen keyboard**: `K` on every page opens a keyboard drawn on screen and played from the computer's keys,
  sounding the instrument of the page, or of the track or pattern under the cursor. `K` (Keyswitch map) on the Instrument
  page and `K` (keyswitch) in the pattern editor move to `W`, one letter for keyswitches on both pages.
- UX-14 **Listening to a drum-track pattern**: a pattern whose clips are all on drum tracks listens through the drum track's own
  instrument where it has one, and otherwise through FluidSynth's drum kit, as a drum pattern does, rather than the
  song's Preview instrument or the piano.
- UX-15 **Space on an empty drum Note step**: in a drum pattern's rows, Space on a Note cell with no note writes C there.
- UX-16 **Drawing only what changed**: the screen kept as a grid of cells, each its character and style, and each frame compared
  with the last so that only the cells that changed are sent to the terminal, the cursor moved only where the next changed
  cell does not follow the last and a style sent only where it changes, after the open-source Ratatui's buffer (MIT,
  credited where its approach is followed); the pages unchanged, every screen identical, the time and output measured
  before and after.
- UX-17 **Smoother gauges**: every horizontal gauge filled in eighths of a cell, whole cells then one of `▏▎▍▌▋▊▉`, so that a gauge
  shows eight times the steps at the same width, its value and width unchanged.
- UX-18 **Cheaper visualizers**: drawn through the grid of cells so that only what changed is sent, at a steady frame rate set by
  the clock that drops a frame rather than queue it, with fewer distinct colors where that leaves more cells unchanged, the
  anti-strobe limit kept; timed before and after.
- UX-21 **The sender falling behind**: When the sender is starved, it does not choke, and the status line says so in
  the warning color; what counts as behind, how often it says so, and the words, designed first.
- UX-22 **The pattern documents' Munge table** checked against the dialog's choices, heading by heading.

## More UX Ideas

- UX-23 **A picker field's mark that is not taken for the other arrows**: A settings field that opens a list of choices shows a
  dim down-pointing triangle after its value (`MSG_PICKER_MARK`). At a small text size, and from a distance, that mark reads
  like the tracker's other triangles and diamonds: the selected row's mark, the play mark, the flyout's mark and the
  keyswitch light. The user asks how a list field could be marked differently, so that the kind of field is still seen at a
  glance and is not confused with those. To discuss with pictures of the candidates at the size they are drawn, before
  anything changes; whatever is chosen changes every settings page, the mockup rules of `.claude/rules/UX.md` and the
  screenshots.
- UX-24 **A view of a progression's chords as keyboards**: The progression editor could have a button that shows
  the progression's chords as drawings, each chord listed with the keyboard the Chord dialog draws, the chord's keys filled,
  so that the changes from chord to chord can be seen. The view scrolls down one drawing at a time and stops at the last,
  never going round. Only where it makes sense: whether it does, and when the button can be offered (a progression's chords
  are numbers in whatever scale a clip plays them under, so a scale has to be known), is to be discussed with the user
  first, on its own, with a drawing by Claude, once the other ideas of the current work are done. What it would mean for the
  code: `Keyboard` and `chord_keys` in `src/tracker/src/keys/shown.rs` already draw one chord,
  `ChordsEditor.in_words` names each chord in the song's scale, and an Inset Window is the read-only window the tracker has
  for looking inside things.
- UX-25 **Info about a set on the Open page, before opening it**: On the Open page, a key on a set's
  row, `I` (Info) say, opens a dialog that says what the file holds before you decide to open it: the set's title, its
  description (the one line saying what it plays), its author, and for each song its name, its tempo and its length when
  played. ENTER in the dialog opens the set and ESC cancels, back to the list, so that a look costs one key and opening
  after the look costs one more. - **What it would mean for the code.** The dialog reads the file the way the Open page
  already reads nothing: `Setlist.read_file` gives the title, description, author and each song's tempo, and the length
  comes from the same estimate Arrange uses (`src/tracker/src/music/lengths.rs`, `measured(song)`), which needs a `Document` of
  the set, so the dialog builds one in memory and throws it away unless ENTER keeps it, in which case opening is already
  done. A file that can't be read says so in the dialog instead, with the file's error, and a file that needs corrections
  says that it would open with corrections and how many. The dialog is a `MessageDialog` with two answers rather than one,
  ENTER open and ESC cancel, which is a `ConfirmDialog` whose buttons read Open and Cancel. The key goes in
  `keybindings.OpenPage` with a legend entry, and the Open page's help names it. - **Undecided.** Whether ENTER on a row
  should show the info first and ENTER again open, which would cost everyone a key on every open, or stay as it is with the
  info on its own key, which Claude would choose. Whether a set of several songs lists them all, or the first few with a
  count, since the dialog has to fit an 80 by 24 console.
- UX-26 **The file picker, shared and better**: Every file picker is one: the Open page
  (`src/tracker/src/pages/set/open_page.rs`, which starts in `examples/`), the MIDI import's, and any later one, the same page given what
  files it shows and where it starts. The files people want may be far outside the tracker's directory, so it needs to get
  there quickly: a full path typed in, with `~` for the home directory, and perhaps recent directories and recent files. The
  MIDI import starts in the home directory until this is designed. Undecided: which of those, and how a typed path is
  reached on a page whose `/` already searches, for which Claude offered a row at the top of the list, "type a path", that
  ENTER opens a prompt on (a directory goes there, a file opens, a path that doesn't exist says so on the status line), a
  letter key, `G` (Go to path), opening the same prompt, or both, recommending the row, since nobody has to know a key to
  get around.
- UX-27 **Marking the chords that fit the scale in the chord picker**: When the pattern editor knows
  the one scale a pattern plays under (the gauge's scale, `Document.pattern_scale`, known when the pattern's uses agree on
  one or when nothing uses it and the current song has one), the chord picker on the Chord row (`ENTER`, the
  `GridChoiceDialog` laid out by `CHORD_GROUPS`) puts a check mark beside each fixed chord whose notes all lie in that scale
  from the step's note, like `✓ M` on a major chord from the root of a major scale. The scale chords (`5`, `3`, `7` and so
  on) are built from the scale, so they always fit and need no mark; the mark is for the named ones, `M`, `m`, `dom7` and
  the rest. Since a new song starts with `C Major` as its scale, the scale is known most of the time, and only a pattern
  played under several scales goes without the marks. What it would mean for the code: a `Chord` or `Scale` method that says
  whether a chord's notes are all in a scale, `GridChoiceDialog` taking a mark per option, and the Chord row working out the
  marks from the step's degree, accidental and octave. The user wants to talk this over before it's started.
- UX-28 **New patterns from the clip page**: `P` (Pattern) already opens a clip's pattern in the
  editor, from Arrange and from the clip page. The clip page could gain two `Button`s under its settings: one that adds a
  new pattern, assigns it to the clip and opens it, so a clip can be filled in without a trip to the Patterns page; and one
  that adds a new pattern as a copy of another, asking which pattern to copy in a picker and then assigning and opening it
  the same way. Because a pattern made this way is used by this clip alone, the editor knows its scale at once, from the
  clip's scene or the song. What it would mean for the code: the clip page building its buttons with `FieldPage.button`,
  `Document.add_pattern` and `copy_named` (the Patterns page's `C`) followed by `set_clip_slot_setting`, then opening the
  editor as `P` does. The user wants to talk this over before it's started.
- UX-30 **Performance Dashboard**: The user's name and idea: a dialog that pops up while a song plays, with dials that nudge and
  tweak the song as it plays, held in memory and not written into the set: the tempo offset of the idea "A tempo offset for
  everything playing on Arrange, while playing live", a key change offset that transposes what plays, and on the same panel
  CC controllers for the instruments, with visual feedback whenever a dial moves. It touches the sender, the backend's thread, which
  would take a message for a knob's value and apply last-moment changes (velocity scale, transpose, mute, CC passed
  through), so a dial is heard at once without a render; a tempo offset needs the render to retime what it hands over
  instead. To discuss: which dials,
  how they are drawn and reached with the keys (a dial in the tracker's characters, `[` and `]` to turn it), whether a tweak
  can be kept into the set afterwards, what an export hears (nothing, most likely), and how the panel would appear in a web
  interface, as part of the declarative UI discussion.
- UX-32 **Collapsing a track or a scene on Arrange**: On the Arrange page, one key, the same for both, collapses what the cursor
  is on: a track to a column one character wide, or a scene to a single line, and the key again opens it, so that a big song
  fits on screen and the parts not being worked on step aside. Touches ArrangeDrawing's widths and heights (track_width,
  scene_lines, the visible tracks and scenes), the cursor, which still lands on a collapsed track or scene, the frame around
  a collapsed one, and the details view. Undecided: what a collapsed track's one column and a collapsed scene's line show (a
  mark, the first letter, a light while it plays), whether collapsing is kept for the session only or saved in the set,
  whether a whole run can be collapsed at once, and which letter it takes.
- UX-33 **Munge as a cornerstone: a wizard in an Inset Window that previews before committing**: Munge becomes one of llamatron's
  cornerstones. In the pattern editor, Munge opens a small wizard in an Inset Window: choose a munge and its values, see the
  result previewed against the pattern, Tab between the piano roll and the rows view of the preview, munge again (another
  munge, or the same one again, such as another random shuffle) as many times as wanted, and only then commit it as one
  edit, or leave with nothing changed. Changes are shown in a different color: easy on the piano roll, where the new or
  moved notes can be drawn over the old in their own color; in the rows view the changed steps' values simply replace the
  old ones, perhaps marked. Claude's UX help is wanted for the design when the work starts. Touches the Munge dialog and its
  picker, the pattern editor's two views (drawn from a copy of the pattern, not the set), the Inset Window, undo (one edit
  for the whole run of munges), Listen on the preview, and color, a new allowance. Relates to "More ways to munge a
  pattern" and "A Munge generator", and to the audit of keys where Munge was named as a mess.
- UX-34 **Listening to a scene on the Scene page, and progress bars on every listen**: The Scene page gains a way to listen to its
  scene, as the clip page and the pattern editor listen to theirs. Listening may need everything else stopped first. With
  it, a question to talk through with the user before anything is built: whether a listen shows a progress bar as it plays,
  and on which pages that makes sense (the clip page, the pattern editor, the Scene page, a picker's preview). To work out:
  what a scene's listen does while a song plays from Arrange, stop the song, refuse, or wait for the bar; whether looping
  clips are cut at the scene's length; and one drawing of the bar shared by every page that listens, the length bars' read
  heads on Arrange being the nearest thing there is. The way in would be Play and Stop buttons on the Scene page, as the
  clip page has.
- UX-37 **Hiding tracks on Arrange**: A key on the Arrange page, the hide key, opens a dialog that lists the song's tracks and
  lets a person hide and show each one, so that tracks a person does not need to see, such as a muted chords track or other
  guide tracks, take no room on the Arrange page. A hidden track still plays and is still followed, as before; hiding
  changes only what Arrange draws. How many tracks are hidden has to be shown somewhere on the Arrange page, so that nobody
  forgets tracks are there. To discuss before building: where the count shows, whether the choice is kept in the set file or
  only for the session, what the cursor does at a hidden track, and whether Scene View, the details view and the exports
  show hidden tracks. For the code: a setting of the track or of the song, the Arrange page's drawing and cursor skipping
  hidden columns, a new dialog, and the key's binding in src/tracker/src/tables/keybindings/.
- UX-38 **How the Chord dialog shows borrowed chords**: The Chord dialog's BORROW FROM SCALE list, a row that borrows no scale and
  then the scale categories, each a button that opens a flyout of its scale types, may be shown another way. To decide with
  the user: what a person wants to see when borrowing a chord, such as the chord each scale would give on the step rather
  than the scale's name; whether the categories stay; and how the list fits beside the other four, which take the 72 columns
  an 80-column console leaves now that the dialog has a DOUBLE list. For the code: the scale list and its flyouts in
  src/tracker/src/pages/chord_dialog.rs.
- UX-40 **Playing lights on the list pages**: While a song plays in real time, the Patterns page lights a playing mark beside each
  pattern that a playing clip is playing at that moment, and the Generators and Chains pages do the same for each generator
  and chain that is active in a clip that is playing. It would use the lights Arrange already has, so that the same mark
  means playing everywhere. On the Patterns page a group's heading lights too, while any pattern of the group is playing, so
  that a closed group still shows that something inside plays. To work out: the transport already knows which clips play, so
  each list asks it which patterns, chains and generators those clips use, a chain counting its generators; whether a
  pattern reached only through a generator lights; and where the mark goes in a row beside the count columns.
- UX-41 **List pages that use the room the console has**: After the main screen's redesign, the user wants the pages that list
  things made more compelling and useful on a console larger than 80 by 24: the set's list of patterns among them, and
  whether some lists should be shown in several columns, a grid to pick from, so that more names are in view. To be designed
  with drawings before anything is built. What it would mean for the code: `ListPage` laying its rows out in columns for the
  size it is given, the cursor moving over them with all four arrows and stopping at every edge, the search, Move mode and
  the `+` row keeping their behavior, 80 by 24 staying as today. For the Patterns page: where the console
  has the room, each row shows the tracks that play the pattern, in the space the row has left, as a column TRACKS that
  reads as the number of tracks and then their names in parentheses, like `(2 lead, pad)`, cut with an ellipsis when the
  names don't fit; the number of uses is always shown, whatever the room. Also settled: a blank line separates the caption
  from the column headings; TYPE becomes DRUM, a solid circle for a drum pattern and nothing otherwise; every column,
  heading and value, is left-justified. What it would mean for the code: `src/tracker/src/document/uses.rs` already
  knows every use, and the Patterns page's USED column the count; the row needs the track names of the uses, without
  repeats, fitted to the width the page is given, and the answer remembered until the set changes. A way to see every use of
  one pattern, as a list of song, scene and track, like the list shown when deleting a used pattern is refused, from the
  Patterns page or the pattern editor, belongs with this: `uses_of` already puts the uses into words, so a key that shows
  them in a `MessageDialog` is most of it.
- UX-43 **A scroll bar wherever a list scrolls**: The user liked the scroll bar drawn at the right of the list in the mockup of
  the "Copy Pattern to Songs" dialog, a column of the list's height whose solid part shows which part of the list is in
  view, and wants to explore where else it could be used. Places to consider: every picker and every list page whose rows
  don't all fit, the Chord dialog's lists, the Open page, the F1 dialog, the pattern editor's rows view and Arrange when the
  scenes or tracks run past the console. What it would mean for the code: one component that draws the bar from the count of
  rows, the rows shown and the first row in view, used by `ChoiceDialog`, `ListPage` and the rest, each giving up one column
  at its right.
- UX-47 **Naming the CC numbers in the track editor's picker**: To confirm when it comes up. The
  track editor's CC 1 to CC 4 fields take a number from 0 to 127, typed or nudged, and the MIDI specification gives most of
  those numbers a standard purpose: 1 is the mod wheel, 7 volume, 10 pan, 11 expression, 64 the sustain pedal, 71 resonance,
  74 brightness, which is the filter cutoff on most synths, and so on. ENTER on one of those fields would open a picker
  listing every number with its name beside it, like `74 brightness (filter cutoff)`, searchable as every picker is by
  typing, so that typing `filt` finds the number for a filter sweep without looking it up, and the unnamed numbers would be
  listed as numbers alone. The pattern editor's CC row labels, which say the lane's number, like `CC 1 (74)`, could add the
  name where the cell width allows. What it would mean for the code: a table of the standard names in
  the names crate (`src/names/src/midi.rs`), the CC fields' ENTER opening a `ChoiceDialog` built from it in place of the number prompt
  (`MSG_CC_PROMPT`), with `+` and `-` still stepping the number, and the names as `MSG_` constants since they're shown.
- UX-48 **What else goes on the Global tab**: a review of which preferences belong in the config file,
  `~/.llamatron/settings.yml`, and so on the File/Global page's Global tab, beside Track Inst. Default: what a person
  would want the same in every set rather than carried by one.
- UX-50 **Color: a light terminal's palette, and switching itself off**: Color has arrived allowance by allowance
  (`.claude/rules/UX_DRAWING.md`, "Drawing"), the themes' stripes among them, in place of the one switch first imagined. Two things
  are left. The colors were chosen on a dark terminal, so each wants checking on a light one, with a second palette if any
  reads badly: `Style` in `src/tracker/src/screen/drawing.rs` is the one place styles are named, so a palette is a mapping from
  each of its names to a style, picked when the program starts. And color should switch itself off where a terminal
  cannot show it, with no setting: what to look up is how a terminal reports its background color and its color depth,
  and the `COLORTERM` and `NO_COLOR` environment variables, which a terminal sets and a person can set to switch color
  off. Also wanted: the piano roll's cursor box in a color of its own.
- UX-51 **Keys for the rest of what's global, to discuss**: What works on every page is a Ctrl+ key or a function key, so that the
  plain letters are always a page's own (`.claude/rules/UX.md`, "Keys"). Two things are left to discuss. New and
  Save As are still plain letters on the File/Global page, and whether they count as global and should take Ctrl+ keys too.
  And whether the things that matter most, Save, Export and Open, could take function keys as well, since one key is easier
  to type than Ctrl and a letter; F1, F2 and F3 are taken, macOS keeps F9 and above for its windows, and on a Mac the
  function keys need Fn unless they're set to standard keys, which weighs against it. Ctrl+C, Ctrl+Z and a few others are
  taken already.
- UX-53 **Every object has a unique name**: All objects must have unique names. Patterns, tracks, scales, generators and
  chains already do, within each kind, because the file stores them by name. The exception is scenes: their names are
  optional and can repeat, which is why the grid's `ClipRow` and `ClipColumn` have ids today. Making this a rule means: -
  **Scenes always get a name,** and a unique one. A new scene already gets a name like `scene 3`, so mostly this means
  refusing duplicates, and naming the unnamed scenes in older files when they load, by the defaults rule. - **Unique within
  a kind, or across all kinds?** A pattern and a chain both called `bass` don't clash today, because every reference says
  what kind it names. Unique within each kind is probably enough, but this needs deciding, and sections may change the
  answer if patterns belong to sections. - **Ids may become unnecessary.** With unique scene names, the ids on `ClipRow` and
  `ClipColumn`, which exist only because names could repeat, could perhaps go, and the clip tree's file names, which use
  ids, could use names instead.
- UX-54 **A gauge dialog for picking a number cell's value**: To sketch before anything is built:
  ENTER on a cell that holds a number in the pattern editor, Velocity, Prob, a CC row, Octave or a register change like `AX
  +=`, would open a dialog with a gauge, the way ENTER on the Chord row opens the chord picker, so that a value can be
  picked by sight, with the arrows moving along the gauge and digits still typing. The register note and velocity rows are
  toggles, so they'd have no such dialog. The user wants example sketches first, drawn the way the pattern editor sketches
  were, before deciding. What it would mean for the code: a dialog in `src/tracker/src/dialogs/` drawn from the gauge
  pieces the Degree row and `SignedGauge` already have, and an ENTER key on `NumberRow`, `ControlRow`, `CcRow` and
  `OctaveRow`, which today only take digits and `+/-`.
- UX-60 **J for Jump, everywhere**: `J` (Jump) is the one key that jumps from a field to the page of what it names, reserved
  for that across the program: on the Track page, with the cursor on the Instrument field, `J` opens that instrument's
  Instrument page; the clip page's list of patterns already jumps to a pattern with it; every field naming a thing that
  has a page of its own (a scale, a groove, a chain, a pattern, an instrument) offers it the same way, and no page binds
  `J` to anything else.
- UX-61 **FluidSynth chosen as a person expects**: choosing FluidSynth as an instrument's engine gives it General MIDI's
  Acoustic Grand Piano at once rather than no sound; and the device is shown as "FluidSynth" wherever the program shows
  it, never as the file's `*FluidSynth`.
- UX-62 **Drum pages saying so**: the stripe at the top of the Instrument page of a drum instrument reads "EDITING DRUM
  INSTRUMENT", and the pattern editor's of a drum pattern "EDITING DRUM PATTERN", the whole caption in capitals; and a
  Percussion or Melodic choice that can no longer change, such as an instrument's role once a drum track plays it, is
  not shown. Nor is a FluidSynth instrument's Channel where it is chosen automatically and cannot be changed, nor a drum
  instrument's where drums are fixed on channel 10.
- UX-63 **A DRUM column on the Instruments page**: the list of instruments gains a column headed DRUM, just before CH, holding
  `●` for a drum instrument and nothing for one of notes.
- UX-64 **Drum engines first for a drum instrument**: on a drum instrument's Instrument page, the Engine picker lists the
  drum engines, such as MechaDrum, first, sorted by name, then a divider `---` that the cursor passes over and cannot
  choose, then every other engine, sorted, since any engine may make a percussion sound.
- UX-67 **A disabled generator's tab drawn dim** (DESIGNS.md, "UX-67").



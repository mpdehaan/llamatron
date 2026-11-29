# How the tracker behaves

The rules for every page, dialog and message of the text UI. Exact layouts and colors are in "Drawing details", at the end. `docs/GETTING_STARTED.md` ("Keyboard Control") tells people the same rules; a change here
changes it too. A new thing looks like the existing thing it is most like.

## Nothing hidden

- Nothing in the program acts or is connected where a person cannot see it and undo it: one thing moves or changes
  another only through a setting shown on its page, with its way out shown there too. A new fixed connection, hidden
  adjustment or automatic behavior needs the user's yes. The built-in synths' instance of this rule is in
  `.claude/rules/SYNTHS.md`.

## Keys and legends

- **Everywhere keys** are Ctrl+ or function keys, never letters: Ctrl+S save, Ctrl+O open, Ctrl+X export, Ctrl+T silence, Ctrl+Z
  undo, Ctrl+Y redo, F1 help, F2 rename (beside `N`), F3 about, Ctrl+C quit at once from
  anywhere with no question, ending real-time playback. Quit is
  plain `Q` on the main screen alone; A page's footer shows only its own keys; the F1 dialog lists all,
  the everywhere ones in capitals (SAVE, OPEN, HELP).
- **F1** lists the everywhere keys, a blank line, then the page's keys, in two columns, and nothing else: no page has a help
  text; ENTER, ESC or F1 closes it. F1 and F3 do nothing inside a dialog.
- **One letter, one action**: `N` rename, `C` copy, `M` move, `S` sort, `Bksp` delete, `A` add, ENTER open or choose. Every
  page listing named things has all of them, except the Patterns page (grouped) and the Generators page (always sorted by name), which have no move and no
  sort; a new item is added with `A` and placed with `M`, so list pages have no `I`, which inserts on Arrange and in the step
  editors. Accepted exceptions, each on a kind of page where only one meaning is ever on screen: the main screen's letters,
  which open pages; `M` munge, `S` size and `R` reconfigure in the pattern editor; `S` cell length in the groove and guitar
  bar editors and `R` ready-made in the guitar bar editor; `D` remove step or cell in the step editors and details on Arrange;
  `G` grab, `E` entry size and `H` chord on the piano roll; `V` played in Scene View;
  on Arrange, `M` mute and `S` solo for the cursor's track, `T` cut and `P` paste in place of Move mode, and `V` Scene View
  (the user's choice). ENTER
  on a Name field reads `rename`; `edit` is for what opens an editor.
- **No Shift, and no Ctrl or Shift with an arrow**; new keys are plain letters or unshifted marks. Shift+Tab in a grid picker is
  the one exception.
- **`[` dec and `]` inc** wherever a value steps, as two legend entries: on every pattern-editor row, settings pages, the offsets
  and groove editors. On the Chord, #/b, Dot and Use Draws rows they cycle choices, Space or ENTER also stepping forward (Space
  alone on Chord, whose ENTER opens the picker). On the piano roll they are `[` shrink and `]` stretch; the roll neither inserts nor
  removes a step (the user's rule). `-`, `+` and `=` still
  step, off the legend.
- **Tab moves between the parts of a page, and from the last part back to the first**: completes a search, switches the pattern
  editor's views, turns a grid picker's pages, moves between the Notes page's text and buttons, into and out of Arrange's
  locked cell, and between a settings page's or the song wizard's row of tabs and the box under it. Nothing
  else takes it. A settings page's buttons are reached with Down. Scene View jumps a bar with PgUp and PgDn; inside a tab box
  PgUp and PgDn choose the previous and next tab, keeping the cursor's column where they can; elsewhere they jump between
  section headings.
- **Nobody needs to know a key**: every page with rows has a cursor moved by Up and Down, followed by ENTER, with `▶` on the
  selected row; every key is shown in the legend or, if left off it, in F1. Each screen lists its keys once. Home and End, and the piano roll's `X` (Split) and `G`, are off the legend.
- **Cursors stop at every edge** and MUST NOT wrap without asking the user.
  Stepping a short fixed cycle MAY wrap, but a chord's quality, tensions and scale, and any new long list, stop at both ends.
  Tab through the Chord dialog's lists and a grid picker's pages MAY wrap.
- **Reverse video is for things that act**: key labels, buttons. An edited or chosen value is marked only with `▶`. Exception:
  a visualizer mode's name, shown for eight seconds near the bottom.
- **Every cursor motion is `move`** in the legend, whichever arrows do it; where Up and Down and Left and Right all move, the
  footer shows one `←↑↓→ move`. Move mode's arrows `carry`, since they move a thing, not the cursor.
- **Legend order**: ESC, the arrows, the keys the page has in all modes, then the rest. A key acting on a step says so in full:
  `insert step`, `remove step`, `insert cell`, `remove cell`. Every legend and F1's list of keys fits 80x24.
- **Space on Arrange** plays and stops whenever a track of the song plays through an instrument that can sound, which
  the play marks show, there being no Real Time switch; ENTER stays edit. On the corner over the scene names:
  the song from the top, or stop all; on a scene's name: from that scene, or stop all; on a clip: that clip, or stop its track.
  The mark under the cursor, `▶` or `■`, and the legend say which. A song played from Arrange plays on through every page; edits
  are heard at the song's Live response; only a listening page's preview stops when its page is left; the corner or Ctrl+T stops
  the song. While playing, a track or scene with clips cannot be deleted; anything can be inserted. A start by hand while
  anything plays is at the next bar. A looping clip never holds its scene: the scene ends when its non-looping clips end, and the
  loop stops where the next scene starts on its track; only a scene whose every clip loops waits. A
  preview started while the song plays stops the song first, and so does one on a FluidSynth channel a track of the song
  plays on. A clip launched by hand while a play goes on, and each lap of a looping clip, plays another take: new random
  choices of its own, take 0 drawing as an export does. A MIDI device connected after llamatron starts is used after a
  restart.
- **True or false** answers to Space and ENTER alike, one legend entry `Space/ENTER`: toggle rows, `Toggle`
  fields, a silent step in the offsets editor, the piano roll's pencil, the Use Draws rows' cycle. A picker on the roll takes a
  letter: `H` for the chord, drawing a note at the cursor first on an empty step.
- **Move mode**: `M` picks up a list row; arrows carry it; ENTER, ESC or `M` drops it; one move is one undo step. A carried
  name is drawn between `<` and `>` in place of its spaces. Only those keys work meanwhile.
- **Cut and paste on Arrange**: `T` cuts the scene, track or clip under the cursor, its box turning green, and nothing moves
  until `P` pastes it: a scene after the scene under the cursor, a track after the track, only among its kind, a clip into an
  empty cell of its pattern's kind, as one undo step; ESC lets go of the cut.
- **Arrange adds with `I`**, which inserts a scene or a track of the cursor's kind after the cursor; Arrange has no `A` and
  draws no `+` row or column, save the `+` of a group an older set has no tracks of, where `I` makes its first track. The
  main tracks come first, then a green double line, then the drum tracks, each in the file's order; a track's kind never
  changes, and a song keeps at least one of each. Green frames the headings: the scene names' double line, the rule
  under the track names and the double line between the groups; the lines between clips stay light blue.
- OK, YES, NO, CANCEL, ENTER and ESC are written in capitals everywhere: buttons, legends, help, messages, documents.
- **ESC closes the topmost thing**, one layer at a time, and never quits: a dialog, an Inset Window, a locked cell, then the page.
  In the song wizard, outside a part's settings, ESC always asks before closing, starting on NO.
- Every list a page adds to has a `+ (New)` row at the bottom, where ENTER does what `A` does; Arrange alone adds with `I`.
- **Dialog answers** are boxed buttons, the selected one double-lined: Left and
  Right move, ENTER presses the selected one, and ESC is NO or CANCEL. A dialog of OK, or of YES and NO or OK and CANCEL, with
  nothing else to do, has no letter keys, and its buttons show their names alone; a dialog of fields reaches its buttons with
  Down. Only a choice of three, quitting with unsaved changes ("Quit without saving", "Save, then Quit", "CANCEL"),
  keeps a letter on each button. The key line under the buttons lists only keys no button shows.
- **A dialog's title is its question**, such as "Delete pattern (tune)?"; the text under it says only what the title does not,
  and a question that says all in its title has nothing under it. A dialog that asks for a name is titled "New" and the kind,
  or "Rename" or "Copy", the kind and the name in parentheses: "Rename pattern (tune)".

## Settings pages

- Up and Down pick a field; `[` and `]` step; ENTER types or chooses; `Bksp` clears. `Bksp`'s legend says what it brings back,
  as the field then shows it: `from song` (or scene, pattern, instrument) for a value from above, `(none)`, or the default value
  itself, such as `127`; `clear` only where the field then shows nothing. Left and Right never step a value on a
  settings page: they only move, along a row of cells, the buttons or the row of tabs, and inside a tab box to the field beside
  in the next column, the nearest by line (a shorter column's last), stopping at the sides. Inside a tab box Up and Down keep to
  a column: at its head Up goes to the row of tabs, at its foot Down goes to a footer under the row, such as a button for the
  whole tab, or out of the box to what is under it, and Up from under the box comes in at the foot of its first column.
- A tab box keeps its columns in one row, never two, so that what stands under it, such as the Listen button, stays on
  screen: where the row is wider than the box, the box shows as many columns as fit, always the cursor's, scrolling
  sideways as Left and Right move on, a dim line over the row saying how many are hidden at each side (`◀ 1 more`,
  `3 more ▶`). A tab box takes the height of its tallest tab, so that changing tab never moves what is under it;
  where that is more than the page has room for, the box is cut to fit, never to fewer than three rows, its bottom edge
  always drawn and its rows scrolling to keep the cursor's in sight, so that what stands under it stays on the page. In a one-row editor Up and Down
  also step. A value with its own list of choices opens a picker with a letter. A gate is stepped or typed,
  never doubled or halved.
- A blank line above the first setting, after a starting Name, and above the first section. Labels take the width of the longest
  field, shown or not, so opening a section never moves values.
- Settings pages group their fields in tabs and columns; accordion sections stay only on long scrolling pages of rows, such as
  the pattern editor's rows view and the Draws page. A legend lists only the keys that do something where the cursor is.
- Sections like the rows view's accordion: `+ Name` closed, `- Name` open, Space or ENTER toggles, PgUp and PgDn jump, closed
  until opened and remembered by name for the session, `(set)` on a closed heading holding a value.
- Action rows are `Button`s after one blank line below the settings, key reversed then name. Buttons stand in one row where it
  fits, otherwise one per line in brackets, reached with Up and Down. A button deep in a page needs no key; only what is pressed
  often keeps a letter.
- A value from above shows what it takes and where from: `A Minor (from scene)`, `With Scene (from set)`; its picker's first entry
  takes it from above again.
- On the built-in synths' pages, every number with a fixed lowest and highest value whose values run continuously is a
  horizontal gauge, stepped with `[` and `]` and typed with ENTER (the user's rule); a count or a CC's number stays a
  plain number.
- A field whose ENTER opens a picker (`enter_what` is `legends::What::CHOOSE`) shows a dim `▾` after its value.
- A table-like layout gives each column the room of its heading or widest possible value, every choice included, so columns
  never move.
- A list of a field's values is one list in the values' order, the value from above marked in it (`middle (from genre)`); picking
  it gives the field back; a value identical in effect to the marked one is left out.

## Pickers and lists

- Pickers are sorted by name ignoring case, and stepping a field goes in the same order. Non-name entries (`(none)`, `off`) come
  first in fixed order. A fixed set with its own order (step sizes, directions, export kinds, munges, Reconfigure) keeps it.
- A list's first heading says what choosing picks, never `NAME`: `SELECT PATTERN`, `SELECT CHAIN`, `SELECT FILE`
 .
- A name is at most 30 characters; lists keep 30 cells for names and the next column starts there. Longer names
  from older files stay, shown cut with an ellipsis. A clip's name may hold up to 60, such as the
  import's `S01:a1,a2,a3`, and is shown cut at 30 with an ellipsis.
- A list page shows items in the file's order; `S` sorts for good; a picker never changes the order.
- A flyout, a box a dialog draws over itself for a row drawn as a button (`[ Common ]`), offers a second level without a dialog
  over a dialog, which is avoided. Windows stacked several deep cascade down and to the right. A window leaves a blank line above
  its bottom edge.
- A picker opens on the current choice and leaves out what would mean nothing, like the pattern itself in Load over.
- A picker searches as you type: `search: ba`, Bksp erases, Tab completes as far as all agree, ENTER picks, ESC cancels.
- A list page searches with `/`: status shows `/ba`, Bksp, Tab completes, ENTER keeps the cursor and shows all again, ESC puts it
  back, and F1 lists it.

## Names the tracker makes

All made by the model's naming (`src/model/src/objects/naming.rs`):

- Lowercase, underscores for spaces (`c_major`), except a note's name in a scale's name (`C_major`, `F#_harmonic_minor`).
- A new thing is its kind's word, a dash and one more than the highest number in use: `pattern-1`, `scene-1`, `scale-1` (a scale is
  never named after its notes, except by an import). A blank pattern made on Arrange takes its track's name: `lead-1`.
- A new track is named `main` or `drum` and one more than the highest number of that word in use, with no dash: `main1`,
  `drum2`.
- A copy or clash counts: `foo` gives `foo-2` (never `foo-1`); a name ending in a number counts up, keeping its joiner (`bass-2` to
  `bass-3`, `name1` to `name2`, `bass 2` to `bass 3`); never a number after a number.
- Names compare without regard to case and are kept as typed; a file holding both still opens. Taken means anything it could be
  confused with. Existing names in a file stay as written.

## Dialogs and the status line

- A dialog asks one thing; ENTER answers, ESC cancels, nothing changes until answered.
- Deleting anything in use is refused with up to five uses listed; otherwise it confirms. Deleting a scene, track or clip always
  confirms; the last scene of a song, and its last main track and last drum track, are refused in a dialog. Saving and quitting with unsaved changes ask first;
  nothing is saved or exported unasked.
- Opening a file never changes it. A file with values out of range opens only after a dialog lists what each becomes, and YES
  opens it unsaved. The command line refuses to export such a file without `--force`.
- The status line, one dim line above the legend: what the last key did when not obvious, where a save or export went, what an
  undo undid, why a key did nothing; the next key clears it. A refusal is amber. A message needing an answer, or that must not be
  missed, is a dialog.
- A status message is a lower-case fragment with no full stop (`saved to first.yml`), keeping only typed names' and key names'
  capitals. A dialog message is a sentence. A raised error is a lower-case fragment, with its place put in front of it.

## Wording

- A Mod Matrix source or destination is named by its slot or block, then ` / `, then its parameter, each word of
  the parameter's name capitalized: `Mod 1 / Rate`, `Mod 2 / Slow X`.
- Names of products and makers in what the program shows: `.claude/COMPLIANCE.md`.
- A bad value: `x must be ..., got value`; a wrong type: `expected a Note, got value`; only the value after `got` keeps its repr.
- Names in parentheses, `no pattern called (tune)`, never quotes.
- Lists joined with commas; choices are listed only for fixed sets (`expected one of: AX,
  BX, CX, DX`).
- Say `integer`, `true or false`, `directory`, `scale type`, `clip`, `export`, `cannot`; never `like` (use `such as 1/8`). An empty
  field shows `(none)`; a sentence says `no scale`. Counts are numbers.
- Text is formal, exact and as short as it can be while obvious: no chatty phrasing, no caption repeating a title, no word leaning
  on assumed knowledge ("usual", "go back to"). Choices read the plainest way a person says them: "only this section", "going
  forward". Mockups and proposed wording follow the same rules and the tracker's existing style.
- Text never addresses the reader: no "you" or "your". A place or a value is stated as a label and what it is, such as
  `config file: ~/.llamatron/settings.yml`.

## Drawing

- **Shared widgets draw everything they can**: a setting line, a row of cells, a table row, a heading, a tab box, a
  button row, a list row, a picker's list, a dialog's frame, a legend, a step grid, a frame or rule and a search are
  drawn only by their widget. A page says what to show and the widget how; a page MUST NOT pad, center, measure or cut
  text for layout, nor write a box character, outside a widget.
- **Widths are terminal cells**, measured by the one cell-width function, never by a count of characters or a format
  width. `check-page-drawing` (`src/checks`), run by the commit check, holds the pages outside the bespoke
  layouts to it and to the widgets' box characters.
- **Box joints are worked out, never chosen**: every box character comes from the junction function, a frame or a grid
  builder.
- **A bespoke layout needs the user's yes**: a page draws its body by hand on the canvas only where no widget can show it
  and the user agreed, today Arrange's grid and its details, Scene View, the pattern editor's grids, the main screen's cells,
  the visualizers and the title card. Its file says why at the top, and it still reports where each thing that takes the cursor is drawn.
- **A new widget, or a new kind of one, is proposed first**, with a drawing, the existing widget nearest to it and why
  that one cannot grow to it; it is built with unit tests of its widths and joints before a page uses it.
- **Two near-copies make a widget**: where a second page draws the same shape of thing as another, such as a button that
  changes its name or a value from above, the first is moved into a shared widget rather than copied.
- **A page draws only inside the area it is given**, never reading the screen's, the header's or the legend's height,
  and drawing stores nothing the keys read: what the keys need of the layout is worked out by the layout and kept until
  the width or what is shown changes.
- **Every page passes the layout checks** at 80x24 and 160x50 (`.claude/rules/TESTING.md`); a page that fails is fixed,
  never exempted without the user's yes.
- Bold, dim, reverse video, box characters and `▶`, because terminal backgrounds differ; everything fits 80x24. Color only where
  "Drawing details" lists it; the visualizer never strobes or flashes.
- Where lines cross or meet, the joint is the box character joining them with the right arms, breaking neither line (a plain beat
  edge crossing a dim rule meets it in a plain joint). Check every crossing by rendering before showing the user.
- A double-lined box is never bold, since many fonts draw bold double-line characters short of the corners; what it holds MAY be
  bold (`drawing::Style::SELECTED_EDGE`).
- Bars are block characters; an on toggle is `●` (ties and glides too); a cell that cannot take a value is a light `/` (never on
  the Use Draws rows).
- A page's live drawing, such as a gauge's playing marker, moves at a calm rate chosen to be easy to watch, never
  flashing; a drawing of what a module or an envelope is doing waits until a rate is agreed.
- Every page but Arrange has a theme stripe by its kind in place of the header's rule.
- The crumbs say where ESC goes back to; a page reached two ways shows two trails: `PATTERNS › tune`, `ARRANGE › pattern: tune`,
  `ARRANGE › clip: (scene 1, lead) › pattern: tune`. A page that jumps elsewhere gives the opened page its crumbs.
- An Inset Window is a read-only window over a page, closed by its key or ESC. `P` is the one key for looking inside things,
  except on Arrange, where `V` opens Scene View and `P` pastes.
- The song wizard is a row of tabs, Genre, Band, Composition, Form and Apply, over a box: a tab with parts lists them at the
  left of the box, each shown, its own fields first, and the settings of the part under the cursor at the right; `< Back` and
  `Next >` at the foot of the box, showing their keys PgUp and PgDn, open the tab before and after, the last tab having Back alone; Apply is a button after the Apply tab's summary. A tab not ready yet is dim and says
  why in its box.

## Drawing details

The exact layouts and colors, read when drawing or changing these; the rules above are what they serve.

### The main screen

One block of buttons, the same size on every console, at the top left, never stretched. Arrange is a bar across the top, as wide
as the three columns under it, a regular button with no details. Then three rows of three, in the order a song is made: Songs,
the Wizard, Patterns; Scales, Generators, Draws; Grooves, Instruments, Instruments spanning two cells until the Bus page takes the second. Then a blank line and one bar as wide
as the grid with the file's six actions in two rows on the grid's columns: Open over Save, Import over Export, File/Global over
Quit, each column's keys under the keys of the buttons above and its names starting at one place. Every bar and row ends at one
place on the right. All four arrows move by the geometry drawn; Down from Arrange returns to the button the cursor came from. The
selected button alone has the double-lined box and a bold name; the bar's selected action is in reverse video inside the bar's
double box; every key label is bold and reversed; each list page's button has a count. The status line is empty but for a refusal
or warning; the theme stripe carries no caption; while a song plays the header's second line shows `▶ 0:22 / 3:00`. Open, Export
and Import (Load MIDI) answer to the plain letters `O`, `X` and `L` here alone; Save stays Ctrl+S since `S` is Songs.

### Cursors on grids

The pattern and groove editors reverse the cursor's cell. The offsets editor marks the cursor's column at both ends, `<<4>>` and
`<+7▲>`, in reverse video. The piano roll stands the cursor's cell between two double bars, shading a note under it
(`▓▓▓▓▓`) or reversing an empty cell's blank, the rule beside the cursor's row meeting the bars in double-armed joints; a note an
inversion plays an octave up is hollow (`░░░░░`, `▒▒▒▒▒` under the cursor). Arrange boxes the clip, scene, track or `+` under the
cursor, since reverse video would hide its bars.

### Flyouts and cascades

A flyout (`Dialog.flyout_lines`, `FLYOUT_SHIFT`) is as large as its dialog, two cells down and right, covering what lies under it;
the row whose choice was made shows it after `▸` (`[ Common ▸ Major ]`). Space or ENTER opens it, Up and Down move, ENTER picks,
ESC or Left closes it unchanged. The Chord dialog's categories of scale types were the first.

### The Chord dialog's keyboard

One blank line under its sentences: the scale's keys outlined (`▒▒▒`, cyan), the chord's filled (`███`, green), the rest hatched
and dim, the root's name in brackets, following the cursor. Shown only where every use of the pattern plays it under one scale and
the console has the lines; it takes no key.

### The header

Two lines over the rule or theme stripe. Line one: the crumbs at the left, llamatron centered, the open set and the save mark at the
right. Line two: the current song and the length at the right. Set and song are one left-justified block just left of the save mark
and length, so llamatron stays centered, giving way when needed. Save marks: `● unsaved` (no file), `● unsaved changes`, `○ saved`.
The stripe carries the caption, black on a light theme and white on a dark one: `PATTERNS`, `EDITING PATTERN: tune`. The version is
shown by F3 alone. F3's About shows the cow, version and build date, links, a quote and the license.

### Colors

The tracker draws with bold, dim, reverse video, box characters and `▶`. Color is allowed only here:

1. Real-time lights: the red `■` on a playing clip, the green `●` after a sounding track's name (`Style::PLAYING`, `Style::SOUNDING`);
   the shapes change too.
2. The title card (`src/tracker/src/screens/title_card.rs`), all blue; the scrolling `DEMO:` name light orange.
3. Arrange: the grid's lines light blue, always (`Style::DETAILS_DIVIDER`), and its frame green (`Style::GRID_FRAME`): the scene names' double line, the rule under the track names and the double line between the main and drum tracks; in the details view (`D`) chains and generators green (`Style::DETAILS_GENERATOR`), a
   Tab-locked cell's box green (`Style::DETAILS_LOCKED`), `stock` red (`Style::DETAILS_STOCK`).
4. Scene View: each track's notes a color of its own, two in a shared cell, its legend in the tracks' colors, its Inset Window
   purple for patterns as written and the splash's blue as played.
5. Each page's theme stripe, by kind; the main screen's white.
6. The status line: a refusal in amber (`Page.refuse`, `Style::REFUSAL`); a delete question's title red (`Style::DELETE_TITLE`).
7. The piano roll's read head light yellow (`Style::READ_HEAD`), never over a note's bar.
8. The Chord dialog's keyboard.
9. The piano roll's keyswitch light `◆`, magenta (`Style::KEYSWITCH_LIGHT`), in the top pitch row on screen, over a bar if one is
   there.
10. In a recording nobody performs (`Launch.boxes_playing_scene`), a blue double box around the playing scene's name
    (`Style::PLAYING_SCENE`) and none around the cursor; with `--announce` (`Launch.announce`), `SCENE: verse`
    (`MSG_SCENE_ANNOUNCED`) in reverse video for `NAME_SECONDS` (`src/tracker/src/screens/arrange/arrange_page.rs`).
11. The Patterns page's `[ New Pattern ]` and `[ New Pattern Group ]` in the Patterns theme color; a group heading bold.
12. The Draws page's theme and a draw's slot lit while playing, bright violet (`themes.DRAWS`, `Style::DRAW_LIGHT`).

Also colored: the piano roll's chord ghosts green (`Style::CHORD_NOTE`); the song wizard's tree selection bold in the wizard's
theme color (`WizardPage.name_style`); the visualizer (`src/tracker/src/visualizers/`), which never strobes or flashes brightly,
rises and falls gently and is held down by a limiter.

### Inset Window

The Inset Window (`src/tracker/src/screens/arrange/scene_view.rs` today): `INSET` (4) cells in from every edge, a solid band of the view's color drawn as
spaces on that background, outlined in white one cell further out, the closing key's name reversed in the band's bottom corner,
the title reversed inside, the view one cell in. The opening key or ESC closes it; the page's legend lists its keys. Scene View is
the first; list previews will come with `P`.

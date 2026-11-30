# A Model of Widgets for the Text UI

A design note for a maintainer of llamatron's tracker. It surveys how the
pages, dialogs and widgets in `src/tracker/src/` draw today, looks at how
open-source terminal libraries solve the same problems, and proposes one
model in which every box, column and scrolled list is measured, framed,
aligned and scrolled by the same code. It ends with a migration in small
steps, the user's decisions, and the standard widgets every page is built
from (section 7).

## 1. The Problem in One Picture

The user's complaint is that a fix made in one place is not made
everywhere. The recent case shows why. A settings page's tab box grew taller
than its page, and the page's body was cut to the room it had, so the box
lost its bottom edge:

```
  ┌────────┬─────────────┐
  │ Engine │ Oscillators │ ...
  ├────────┘             └──────────────────────┐
  │   Type      ADSR ▾                          │
  │   Attack    ▕██░░░░░░░░░░▏    5 ms          │
  │   ...                                       │
  │   Release   ▕███████░░░░░▏  200 ms          │   <- the body's last line
 ─────────────────────────────────────────────────  <- the legend's rule
```

The fix (`BoxWindow`, `box_rows` and `windowed_rows` in
`forms/drawing.rs`, and `FieldPage::draw` drawing the page twice) is right
for the tab box, but it is the tab box's own. A dialog taller than the
screen has the same fault today and nothing fixes it: `Tracker::screen`
asks a dialog for `dialog_lines(app, width)`, with no height at all, and
`dialogs::laid_over` stops writing at the screen's last line, so the dialog's
heavy bottom edge is dropped. The same is true of any page whose body is
taller than its room, since `page::page_lines` cuts the body with
`lines.truncate(room)` and says nothing.

The fault is not in any one function. It is that every widget answers the
questions "how big am I", "what do I do when I do not fit" and "where is my
edge" in its own way. The model below answers them once.

## 2. What Is There Today

### 2.1 The Drawing Primitives

Everything is drawn as a `Text` (`text.rs`), a line of characters with a
style and spans of styles over it, ported from the Rich library's Text.
Pages return `Vec<Text>`, one per screen line. Two other primitives exist:

- `drawing::Canvas`, one line of cells written at columns, later writes
  covering earlier ones. Arrange, the pattern grids and the main screen use
  it.
- `drawing::BoxCharacters`, thirty-nine box-drawing constants, each chosen
  by hand at the place that draws it.

There is no type for a rectangle, no type for a size, and no layout pass.
Each function takes a width (sometimes a height) and returns lines; its
caller measures what came back with `Text::cell_len` and pads it.

### 2.2 The Widgets

The widgets in `forms/drawing.rs` are free functions over the field tree
of `forms/nodes.rs` (`Field`, with its `Drawn` kind) and `forms/tab_box.rs`
(`TabBox`, `Tab`, `TabColumn`, `Beside`):

| Widget | Function | Measures by | Pads by | Frames with | Scrolls by |
| --- | --- | --- | --- | --- | --- |
| Setting line | `field_lines`, `Drawn::SettingLine` | label width given by caller | `ljust` (format width, characters) | none | none |
| Heading | `field_lines`, `Drawn::Heading` | label width | `ljust` | none | none |
| Row of cells | `cells_line` | none: cells as wide as their values | `CELL_GAP` | none | none |
| Table row | `table_row_line`, `Drawn::TableRow` | widths passed in by the page | `ljust` to `width + 2` | none | none |
| Captioned table row | `Drawn::CaptionedTableRow` | widths passed in | `ljust` | none | none |
| Statement table | `statement_row_lines`, `statement_rule` | `statement_cell_widths`, characters | spaces by `cell_len` | its own rule builder | none |
| Draws strip | `strip_lines` | fixed `STRIP_CELL_WIDTH` | fixed pads | its own `edge` closure | centered, inline |
| Button row | `button_row` | characters | inline arithmetic | its own corners, double when selected | none |
| Boxed column | `in_a_box` | `column_width` (cells) | spaces by `cell_len` | its own corners, dim | none |
| Tab box | `box_lines`, `boxed_tabs`, `tab_row`, `top_edge`, `joint` | `inner_width`, cells | spaces by `cell_len`; cut by `slice_cells` | its own corners and tee choice | `windowed_rows` (rows), `shown_window` (columns), `tabs_shown` (tabs) |
| Fields beside | `beside_lines` | `widest_value`, characters | spaces by `cell_len` | none | none |

The pages draw more of their own:

- `screens/field_page.rs` lays out the settings page: label widths, the
  blank lines, the buttons (`row_of_buttons`, with its own stacked
  variant), and the page's scrolling (`window_of_lines`), and now the tab
  box's window.
- `screens/list_page.rs` draws list rows and scrolls with `shown_around`.
- `screens/one_row_editor.rs`, `screens/pattern/rows_view.rs`,
  `screens/pattern/pattern_editor.rs`, `forms/pattern_grid.rs`,
  `widgets/arrange_grid.rs`, `screens/arrange/arrange_page/mod.rs`,
  `screens/arrange/scene_view.rs` and `screens/main_page.rs` draw grids and
  frames by hand on the canvas. These are the bespoke layouts `UX.md`
  allows; they keep the right to lay out their bodies, but each also builds
  its own rules and corners.

### 2.3 The Dialogs

Eighteen dialog types live in nine files:

| File | Dialogs |
| --- | --- |
| `screens/dialogs/` | `ChoiceDialog`, `PromptDialog`, `GridChoiceDialog`, `SoundDialog`, `HelpDialog`, `MessageDialog`, `ConfirmDialog`, `QuitDialog`, `ExportDialog`, `PickManyDialog` |
| `screens/chord_dialog.rs` | `ChordDialog` |
| `screens/keyswitch_dialog.rs` | `KeyswitchDialog` |
| `screens/keyswitch_map_dialog.rs` | `KeyswitchMapDialog` |
| `screens/new_pattern_dialog.rs` | `NewPatternDialog` |
| `screens/import_dialog.rs` | `ImportDialog`, `ImportedDialog` |
| `screens/grouped_choice_dialog.rs` | `GroupedChoiceDialog` |
| `screens/about_dialog.rs` | `AboutDialog` |

They reach their frame by four routes:

1. `dialog_box`, the common one: a heading, a blank line, the dialog's
   lines, a blank line and the legend, in a heavy box 70 wide unless the
   lines need more, within the screen less `DIALOG_MARGIN`.
2. `framed_dialog`, the same with a heading made by the dialog.
3. `sized_contents` then `box_lines` then `stacked`, for the dialogs with a
   flyout (`SoundDialog`, `PickManyDialog`, `ChordDialog`,
   `KeyswitchMapDialog`), which lay a second box `FLYOUT_SHIFT` down and to
   the right.
4. `laid_over`, which every dialog goes through at the end, centering the box
   over the page.

Two different functions are both called `box_lines`: the tab box's in
`forms/drawing.rs` and the heavy dialog box's in `screens/dialogs/mod.rs`.

The dialogs that hold fields each draw a setting line of their own rather
than the settings page's: `NewPatternDialog::lines` (`{label:<width$}` and
the value with no padding around it), `ImportDialog` (line 227), the rows
of `KeyswitchDialog` and `KeyswitchMapDialog`. A settings page shows a
value as ` 127 ` with a space each side (`drawing::padded`); New pattern
shows `127`. These are near-copies that already drift.

### 2.4 Near-Copies, Counted

| Shape | Places that draw it | Count |
| --- | --- | --- |
| A rectangle's corners and edges | `button_row`, `in_a_box`, `boxed_tabs`, `tab_row`, `statement_rule`, `strip_lines`, `dialogs::box_lines`, `pattern_grid::rule_line` and `append_edge`, `rows_view` `rule` and `rule_between`, `pattern_editor::rule`, `arrange_page::grid_rule` and `frame`, `widgets/arrange_grid.rs`, `main_page` cells, `one_row_editor` edges, `scene_view` | 17 builders, no junction function |
| A box double-lined when selected | `button_row`, `main_page` cells, Arrange's cell frame | 3 |
| A centered scrolling window | `dialogs.rs` 936 and 1788, `list_page.rs` 416 (`shown_around`) and 550, `chord_dialog.rs` 273, `strip_lines` 168 | 6, one named |
| A least-scroll window | `one_row_editor::window_of_steps` and `pattern_editor::window_of_steps` (identical), `field_page::window_of_lines`, `windowed_rows`, `rows_view::scrolled_shown`, `PromptDialog::typed_line` | 6 |
| Other scrolling | `shown_window` (columns sideways), `tabs_shown` (the row of tabs), `arrange_page` `visible_tracks` and `visible_scenes`, `scene_view` `scroll` and `scroll_sidebar` | 6 |
| A setting line (mark, label, value) | `field_lines`, `NewPatternDialog`, `ImportDialog`, `KeyswitchDialog`, `KeyswitchMapDialog` | 5 |
| A row of buttons | `button_row`, `field_page::row_of_buttons` (stacked), `notes_page::button_line`, `dialogs::message_lines` | 4 |
| A table of cells in columns | `cells_line`, `table_row_line`, captioned rows, statement rows, the strip, `GridChoiceDialog::grid_line`, `HelpDialog`'s `key_columns` | 7 |
| A padding or centering helper | `drawing::padded`, `drawing::fit_aligned`, `forms/drawing::ljust`, `widgets/keyboard::centered`, `title_card::centered_text`, `Field::padded_to`, `SoundDialog::padded` | 7 |

### 2.5 Measuring: Characters and Cells

`UX.md` says widths are terminal cells, measured by one function. The code
measures two ways, and that is the root of most misalignment:

- 93 uses of `chars().count()` in `screens/`, `forms/`, `page.rs`,
  `drawing.rs`, `everywhere.rs`, `exporting.rs` and `svg.rs`, against 30
  of `cell_len` and `cell_width`.
- 14 paddings by Rust's format width (`{label:<width$}`), which counts
  characters, not cells.
- `drawing::fit` counts characters; `Text::truncate` counts cells;
  `Text::slice_cells` is named for cells but slices characters;
  `dialogs::laid_over` slices by characters and measures with `cell_len`;
  `svg.rs` places its text by `chars().count()`.

Every character llamatron draws today is one cell wide by the
`unicode-width` crate, so the two agree and nothing shows. They part the
moment a name holds a wide character (a typed name in another script, an
emoji in a file name from an import): a line padded by characters comes out
one cell longer per wide character, and the box's right bar moves out.

### 2.6 The Envelopes Headings

The screenshot `docs/screenshots/synth_envelopes.svg` was read cell by cell.
On the headings line the box's right bar stands in the same cell as on the
lines below, so at the screenshot's width the bar is not out of line. What
does stop short is the heading itself: a column's heading is a lone bold
line (`column_lines`, `Text::styled(INDENT + heading, BOLD)`), padded with
plain spaces to the column's width and joined to the next column with
`COLUMN_GAP`. Nothing ties the heading to the extent of its column, so it
reads as text floating over the fields rather than as the head of a column
that runs to the box's edge. `svg.rs` also leaves out runs of plain spaces,
so in a browser the gap between "Env 1 (amp)" and "Env 2 (filter)" is
empty canvas rather than drawn cells. Where the user saw the bar itself out
of line, at another width or on another page, the likely cause is the mix
of character and cell counts above, which this model removes by
construction. This is a finding to confirm with the user (question 1).

### 2.7 Layout Kept by Drawing

`STYLE.md` and `UX.md` say drawing stores nothing the keys read. Today 31
`Cell` fields in 11 files of `screens/` and `forms/` are written while
drawing and read by the keys: `FormState`'s `box_width`, `stacked_buttons`,
`first_line` and now `first_box_row`; the editors' `first_step`; the rows
view's `first_row`; Arrange's layout. It works because every frame is drawn
before the next key, but it ties keys to the last drawing's side effects,
and it is why `FieldPage::draw` must draw twice to fit its box.

## 3. How Open-Source Libraries Model This

Each of these is under a license compatible with GPLv3. The note borrows
ideas only; no code is proposed for copying.

### 3.1 Ratatui (MIT)

Ratatui is an immediate-mode library: the program builds widgets every
frame and renders them into a `Buffer`, a grid of cells, each holding a
symbol and a style.

- A `Widget` has one method, `render(self, area: Rect, buf: &mut Buffer)`.
  It is given a rectangle and draws only inside it. A `StatefulWidget` adds
  a `State` the program keeps between frames, such as `ListState`, which
  holds a list's selected row and its scroll offset. The widget moves the
  offset as little as keeps the selection in sight, which is llamatron's
  least-scroll policy.
- `Layout` splits a `Rect` into parts by constraints (`Length`, `Min`,
  `Max`, `Percentage`, `Ratio`, `Fill`), solved by a Cassowary solver
  (first the `cassowary` crate, MIT or Apache-2.0, now its fork `kasuari`,
  MIT or Apache-2.0).
- `Block` draws a border and title around an area and hands back
  `inner(area)`, so a widget never computes its own inset.
- Since 0.30, neighboring blocks can share an edge (`Spacing::Overlap(1)`
  on the layout) and join it with `Block::merge_borders(MergeStrategy)`:
  `Replace` overwrites, `Exact` merges two line symbols into the one that
  has both their arms where such a symbol exists, and `Fuzzy` finds the
  nearest. The symbols are merged in the buffer, so whoever draws second
  makes the joint, and no widget chooses a tee.
- Unicode width is measured once, in the buffer, with `unicode-width`.

What llamatron should take: a rectangle given to every widget; a buffer of
cells as the only place text is placed; state for scrolling kept apart from
the widget and passed in; joints made by merging arms in the buffer.

### 3.2 Cursive (MIT)

Cursive is retained-mode: a tree of `View`s lives between frames. Its
`View` trait is the clearest statement of a measure-then-arrange protocol:

- `required_size(&mut self, constraint: Vec2) -> Vec2`: the size the view
  wants within a constraint. Sizes go up the tree.
- `layout(&mut self, size: Vec2)`: the size it gets, guaranteed to be the
  size `draw` will use. Constraints come down.
- `draw(&self, printer: &Printer)`: drawing through a printer clipped to
  the view's area and offset.
- `take_focus(source: Direction)` and `on_event(Event)`: focus and keys.
- `important_area(view_size) -> Rect`: the part of the view that must stay
  visible when only part of it fits. `ScrollView` uses it to keep the
  focused field in sight.

What llamatron should take: the two passes, and `important_area`, which is
exactly the "keep the cursor in sight" rule every scrolled box in
llamatron needs, stated once.

### 3.3 Textual and Rich (MIT)

llamatron's retired Python drew with Rich and Textual, and the Rust keeps
their look (`text.rs` is Rich's Text; `fit_aligned` keeps Python's
`str.center` quirk).

- Rich's renderables answer `__rich_measure__` with a `Measurement` of a
  minimum and a maximum width: the narrowest a thing can be without
  breaking a word, and the widest it would like. A table gives each column
  the room its cells' measurements ask for. This is the "widest possible
  value" rule of `UX.md`, generalised.
- Textual's compositor lays every widget out into regions and keeps a map
  of which widget is drawn in which region of the screen, which it uses to
  route mouse events and to repaint. That map is what the ideas file calls
  "a map of every label, value, button and cursor and where each is drawn".

### 3.4 Constraint Models: Box Constraints and Flex

- Flutter (BSD-3-Clause) states its layout rule in one line: constraints go
  down, sizes go up, the parent sets the position. A child is told a
  minimum and maximum width and height, answers with a size inside them,
  and never chooses where it is drawn. Druid and Xilem (Apache-2.0) use the
  same `BoxConstraints`.
- Taffy (MIT), a Rust engine for CSS flexbox and grid, shows how far that
  rule can be taken: rows and columns that grow, shrink and wrap, and grid
  tracks shared by every row. It is far more than a text UI of fixed
  layouts needs.
- iocraft (MIT or Apache-2.0) puts Taffy under a component tree for the
  terminal.

### 3.5 Retained, Immediate, or Between

| Model | Tree lives | State lives | Fits llamatron |
| --- | --- | --- | --- |
| Immediate (ratatui) | rebuilt each frame | apart, passed in | yes: pages already rebuild their `Field` trees from the document each frame |
| Retained (cursive) | between frames | in the views | no: the document is the one source of truth, and a second tree of views would need keeping in step with it |
| Immediate with a map (Textual's compositor, ratatui plus a hit map) | rebuilt each frame | apart; the layout map returned with the lines | yes, and the ideas file asks for it |

The recommendation is the third: the tree is built from the document each
frame, as now; one layout pass measures and arranges it into a rectangle
and returns the drawn lines with a map; the little state that must last
(scroll offsets, which tab, which cell) is kept by the page, keyed by the
id of the node it belongs to, and the layout pass reads it and hands back
the corrected value in the map.

## 4. The Proposed Model

### 4.1 Rules the Model Enforces

1. Every width is a count of cells, and only one function counts them.
2. A node is given a rectangle and draws only inside it. It never reads the
   screen's size.
3. A node measures before it is placed. Its parent places it.
4. Every box character is worked out from the arms that meet in its cell.
5. A frame never loses an edge. What does not fit inside it scrolls inside
   it, through one viewport.
6. Columns that line up are tracks of one grid. Nothing lines up by
   matching numbers in two places.
7. Layout returns a map of what was drawn where; keys read the map, never a
   `Cell` written while drawing.

### 4.2 Cells

A new module, `forms/cells.rs` (or `drawing/cells.rs`), holds the one
measure and the operations built on it:

```rust
/// How many terminal cells a piece of text takes.
pub fn width_of(text: &str) -> usize;

/// Text cut or padded to exactly a number of cells: cut with an ellipsis,
/// padded on the side the alignment says.
pub fn fitted(text: &str, cells: usize, align: Align) -> String;
```

`fitted` keeps `fit_aligned`'s rule for an odd space when centering, so
every centered title stays where it is. `Text::slice_cells` is made to
slice by cells; `ljust`, `padded_to`, the format-width paddings,
`widgets/keyboard::centered` and `title_card::centered_text` all call
`fitted`. `svg.rs` places text by `width_of`. A layout check (section 4.12)
fails any line whose cell width is not its rectangle's.

### 4.3 Geometry

```rust
/// A size in cells.
pub struct Size { pub width: usize, pub height: usize }

/// A rectangle of the screen in cells.
pub struct Area { pub left: usize, pub top: usize, pub width: usize, pub height: usize }

/// The room a node is offered: at most this wide and this tall.
pub struct Room { pub width: usize, pub height: usize }
```

Three plain structs. No minimums in `Room`: llamatron's layouts are fixed
by their content, so a node only ever needs to know the most it may take.
A node that cannot fit even its least (a button wider than the room) says
so in its measurement (section 4.9).

### 4.4 The Node Kinds

Every page and dialog is built from seven kinds of node. Fields, buttons,
tab boxes, dialogs and lists are not new kinds: each is a function that
builds a small tree of these.

| Node | What it is | Today it stands for |
| --- | --- | --- |
| `Line` | one line of styled text, with a role (label, value, mark, heading, remark) and an id where the cursor can stop on it | every `Text` a widget makes |
| `Stack` | children one under another, with a gap of blank lines between named ones | a page's fields, a dialog's heading, lines and legend, a tab's top fields over its columns |
| `Row` | children side by side, with a gap of cells | a row of buttons, the cells of `Cells`, columns of a band |
| `Grid` | rows of cells whose columns are shared tracks, each track as wide as its widest cell, every value it can take included | the label column of a settings page, table rows, captioned table rows, the statement table, the strip, the help dialog's key columns, the grid picker, fields beside |
| `Frame` | a child inside an edge of a weight (light, heavy, double), with an optional header (a title or a row of tabs) and an inset | the tab box, a boxed column, a dialog's heavy box, a button, the strip's cells, Arrange's cell frame |
| `Viewport` | a child taller or wider than its room, shown through a window kept on its important area, with an optional "n more" line | every scrolling helper of section 2.4 |
| `Layer` | a child laid over what is under it at an offset | a dialog over its page, a flyout over its dialog |

A bespoke body (Arrange's grid, the pattern editor's grids, the main
screen's cells, the visualizers, the title card) is a `Custom` leaf: it is
given its area and a canvas and draws as it does now, but through the same
canvas, the same arms (section 4.6) and the same viewport type, and it
reports the spots its cursor can take into the map.

Drawn on the settings page with the Envelopes tab, the tree is:

```
Stack
├─ Frame (light, header: tab row,            the tab box, Name, Default velocity
│  │       footer: "1 more ▶" in the edge)   ... on its first tab
│  └─ Viewport (rows, important = cursor's field)
│     └─ Stack
│        └─ Viewport (columns, sideways)
│           └─ Row (gap 2)
│              ├─ Grid  header: "Env 1 (amp)"  | label | value |
│              └─ Grid  header: "Env 2 (filter)" | label | value |
└─ Row (gap 1) of Frame buttons             Listen
```

The column heading is now the header row of its grid, spanning the
grid's tracks, so its extent is the column's extent, and the band's last
column is given the rest of the row (section 4.8).

### 4.5 One Layout Pass

The pass has two halves, as cursive's and Flutter's have. Each node kind
implements one trait:

```rust
/// What every node of the text UI does.
pub trait Node {
    /// The size the node takes in the room offered: at most the room, and
    /// says whether it had to be cut to fit.
    fn measure(&self, room: Room) -> Measured;

    /// Draw the node into its area of the canvas, and add to the map what
    /// it drew where.
    fn arrange(&self, area: Area, canvas: &mut Canvas, map: &mut Map, kept: &Kept);
}

/// A node's size, and whether it fits the room it was offered whole.
pub struct Measured { pub size: Size, pub fits: bool }
```

`measure` is pure. `arrange` is the only place anything is drawn, and it
draws only inside `area`: the canvas clips every write to the area it was
handed, so a node cannot write past its edge even by mistake (rule 2).

The pass, run by the tracker for each layer of the screen:

```
screen area ─▶ header, body, status, legend (fixed lines, as page_lines)
body area   ─▶ page.tree(app) ─▶ measure(room of body) ─▶ arrange(body)
                                                          │
                       lines ◀── canvas ◀─────────────────┘
                       map   ◀── every node's spots
```

`page::page_lines` keeps its order of header, body, status line, rule and
legend, but gives the body an `Area` and lays it out rather than cutting
its lines with `truncate`.

Measuring twice costs little: the trees are a few hundred nodes, and a
node's measurement for a room can be kept for the frame. The render and the
real-time chain are untouched; the pass runs once per key or frame, as the
drawing does now.

### 4.6 One Frame, One Junction Function

The canvas gains a layer of arms under its characters. A box-drawing cell
is not a character but a set of four arms (up, down, left, right), each
with a weight:

```rust
/// How heavy a line's arm is in a cell.
pub enum Weight { None, Light, Heavy, Double }

/// The arms that meet in one cell.
pub struct Arms { pub up: Weight, pub down: Weight, pub left: Weight, pub right: Weight }

/// The box character with exactly these arms, or the nearest the box
/// drawing characters have where no character has them all.
pub fn junction(arms: Arms) -> char;
```

`Canvas::line(from, to, weight)` adds arms along a run of cells; where two
frames or a frame and a rule cross, their arms add up, and the cell's
character is worked out by `junction` when the canvas is turned into
lines. This is ratatui's `MergeStrategy::Exact`, done by arms rather than
by pairs of symbols, which is simpler to read and to test: one table of
the characters by their arms, built from `BoxCharacters`' constants.

The light and double mixes that llamatron draws today (`╞`, `╡`, `╪`,
`╥`, `╨`, `╫`, `╖`, `╢`, `╜`, `╣`, `╩`, `╬`) are all in the Unicode box
block and come out of the same table; the nearest-match rule applies only
to mixes the block lacks, such as a heavy arm meeting a double one, which
no screen draws today, and the check of section 4.12 fails a screen that
asks for one.

`Frame` is the one node that draws edges:

```rust
pub struct Frame {
    pub weight: Weight,            // light for the tab box, heavy for a dialog,
                                   // double for a selected button
    pub role: Role,                // so that a theme can dim the edge alone
    pub header: Header,            // None, a title, or a row of tabs
    pub inset: usize,              // the space inside the edge, 1 today
    pub child: Box<dyn Node>,
}
```

A tab row is a header kind of the frame: its tabs are drawn as small
frames sharing the frame's top edge, and the gap under the chosen tab is
the absence of arms there, so `top_edge` and `joint` disappear into
`junction`. A selected button is a frame with `Weight::Double`; Arrange's
cell frame and the main screen's selected cell are the same. A boxed column
is a frame with the dim role. The dialogs' heavy box is a frame with
`Weight::Heavy`.

### 4.7 One Viewport

Every window onto something larger is one type:

```rust
/// Where a window onto a longer run of rows (or columns) starts, and how
/// it follows the cursor.
pub enum Follow {
    /// Moves as little as keeps the important place in sight: the settings
    /// page, the tab box, the step editors, the rows view.
    LeastScroll,
    /// Keeps the important place in the middle where the run allows: the
    /// list pages, the pickers, the sound dialog, the chord dialog, the strip.
    Centered,
}

/// The first place shown of a run of places with room for so many, given
/// where it started and the place that must be shown.
pub fn first_shown(count: usize, room: usize, start: usize, important: usize, follow: Follow) -> usize;
```

`first_shown` is a few lines, tested once, and replaces the eighteen
helpers of section 2.4. For rows of different heights (the rows view's
sections, a setting that draws three lines), the viewport works on lines
and the important place is a range of lines, as cursive's
`important_area` is a rectangle: the window moves as little as shows the
whole range.

The `Viewport` node measures its child at the room's width and an unbounded
height (or the reverse for a sideways viewport), takes the room it is
given, asks `first_shown` where to start, and arranges the child shifted
up by that many lines, clipped to its area. Its start is kept in `Kept`
by the viewport's id and returned in the map, so the page keeps it for the
next frame without a `Cell` written in drawing.

A viewport may show what it hides. The tab box's "◀ 1 more" and "3 more ▶"
counts in its bottom edge, the step editors' "more before" marks and a scroll bar (were one
ever wanted) are options of the viewport, drawn by it, so every scrolled
thing that says how much is hidden says it the same way.

### 4.8 Alignment by Construction

Three rules, each held by a node rather than by the pages:

1. **A run of labels is a grid track.** A settings page's fields, a
   dialog's fields and a tab column's fields are rows of one `Grid`, with
   the label in the first track and the value in the second. The label
   track is as wide as the longest label the grid can show, shown or not
   (the current rule: "labels take the width of the longest field, shown or
   not"), because the grid measures every row it has been given, including
   those in closed sections, which are given as rows that measure but do
   not draw.
2. **A value track is as wide as the widest value it can take.** A `Line`
   of a choice measures as its widest choice plus its marks (`widest_value`
   today); a number measures as its widest number. The grid takes the
   widest of its cells. No page passes widths in, so `Drawn::TableRow`'s
   `widths` and `statement_cell_widths` go.
3. **The last thing in a row, or a frame's child, is given the rest of the
   room.** `arrange` is always handed the whole area, and a `Line` fills its
   area with its own style's spaces. A frame's inner area is exactly its
   area less its edges and inset, so the right bar is always in the
   frame's last cell, whatever the child drew. Nothing pads to reach an
   edge, so nothing can stop short of one.

A heading over a column, the case of section 2.6, is the grid's header row,
spanning its tracks and drawn in bold to the track's end. Whether it should
also carry a rule under it is a question for the user (question 2).

### 4.9 When a Box Does Not Fit

One rule for every frame, tab box or dialog:

| What does not fit | What happens | Today |
| --- | --- | --- |
| Taller than its room | the frame keeps its edges and header; its inside becomes a vertical viewport on the cursor's place, never fewer than a set number of rows | the tab box alone (`FEWEST_BOX_ROWS`, 3); dialogs and pages lose their bottom |
| Wider than its room, made of columns | the columns scroll sideways inside, with the "n more" line | the tab box's band alone |
| Wider than its room, made of text | the line is cut with an ellipsis and the map marks it cut | `Text::truncate`, silently |
| Smaller than the fewest rows it can show | the frame is drawn at its fewest rows and the page's own viewport scrolls the whole page | the settings page's `window_of_lines` |

A dialog is given the screen's height as well as its width, so a tall
dialog's frame keeps its heavy bottom edge and its list scrolls inside.
The fitting is done in `measure` and `arrange`, never by drawing twice.

### 4.10 The Map

```rust
/// What the layout drew where, for the keys and for the tests.
pub struct Map { pub spots: Vec<Spot>, pub kept: Kept }

/// One thing drawn: what it is, its id, its role and where it is.
pub struct Spot { pub id: NodeId, pub role: Role, pub area: Area, pub cut: bool }
```

Every node with an id adds its spot. A `Grid` adds a spot per cell; a
`Frame` adds its edge's area; a `Viewport` adds its window and its start.
The page's keys read the map from the last layout (`spots_of`, the box
width, whether the buttons are stacked, the first line shown), so the 31
`Cell` fields of section 2.7 become one `Map` the tracker keeps per page.

The screen reader of the planned page tests reads the same map: "where is
the label Attack", "what value is beside it", "which line holds the ▶",
answered from the map and checked against the drawn lines.

### 4.11 Roles and Styles

The nodes carry roles, not styles: label, value, chosen value, mark,
heading, remark, key, edge, dim edge, refusal. One theme table maps each
role to a style (today's `drawing::Style` constants). This is step 2 of the
ideas file, which waits for a design; the model does not need it to start,
since a node can carry a style until the table is agreed.

### 4.12 Reproducing Today Exactly

The model changes how screens are drawn, not what they show. Each current
rule maps to one node setting:

| Today | In the model |
| --- | --- |
| A setting line: mark, label padded to the longest, value as ` value ` with `▾` dim after a picker | `Grid` row: mark track, label track, value `Line` padded by one each side, mark `Line` |
| A blank line above the first setting and after a starting Name | `Stack` gaps, named by the page as now (`has_gap_after`) |
| The tab box: inset 1, tallest tab's height so that changing tab never moves what is under it | `Frame` with inset 1 whose child measures as its tallest tab |
| The chosen tab open into the box, the others closed | the tab header leaves the arms under the chosen tab out |
| A boxed column's edges dim, its fields not | `Frame` with the dim edge role |
| A dialog 70 wide unless its lines need more, within the screen less 4 | `Frame` heavy, measured at `min(70, screen - 4)`, grown to its child's measured width within the screen |
| A dialog centered, the odd cell to the right, placed by its own box where a flyout is open | `Layer` at the center by `fitted`'s rule, offset by the flyout shift |
| A flyout 2 down and 2 right | `Layer` at offset (2, 2) |
| A row of buttons, the selected double-lined, stacked one a line where they do not fit | `Row` of `Frame`s, light or double; the row measures too wide and chooses its stacked form |
| The strip: label column 7, cells 5, centered on the cursor | `Grid` with fixed tracks in a sideways `Viewport` with `Follow::Centered` |
| The tab row shows as many tabs as fit around the chosen one, with `‹` and `›` marks | the tab header measures and keeps its own window by `first_shown` |

The proof that nothing changed is the comparison of every screen before and
after: the key tour already reaches every place of every page, and for the
migration its screens are dumped as text at 80x24 and 160x50 before each
step and compared after, in a scratch test in `/tmp/claude/llamatron/` that
is never committed (TESTING.md's rule for a one-off change).

### 4.13 The Tests That Hold It

Unit tests, one file per node kind, each small:

- `cells`: `width_of` of plain, wide and combining characters; `fitted`
  cutting and padding to exact cells for each alignment, including the odd
  centering rule.
- `junction`: every character of the table from its arms and back; two
  crossing frames meet in `┼`; a light rule meeting a double edge gives
  `╫` or `╪`; an unknown mix is refused.
- `Frame`: at every width from its least to 160 and every height from its
  least to 50, the drawn lines are exactly its area, the four corners are
  corners, and the bottom edge is drawn; a child taller than the room
  scrolls and keeps the important place in sight (the tab box test that
  now stands in `forms/drawing.rs`, made general).
- `Viewport`: `first_shown` for both policies over every count, room and
  important place up to a small bound, holding that the important place is
  shown, the start moves least (least-scroll) or keeps the place nearest the
  middle (centered), and a full window never shows blank lines past the end.
- `Grid`: every track's cells start in one cell; a track keeps its width as
  a value steps through every choice; a header spans its tracks.
- `Stack`, `Row`, `Layer`: sizes add up with their gaps; a layer covers what
  is under it and nothing else.

Layout checks over the key tour, at 80x24 and 160x50, read from the map
and the lines, no baselines:

- no line is wider than the screen, and no spot is cut unless its node
  allows cutting;
- every box character's arms meet its neighbors' (read back from the
  drawn characters, so a `Custom` body is checked too);
- every frame's four edges are drawn;
- one cursor mark in the focused layer;
- the values of a grid track start in one cell;
- the legend and F1 fit 80x24.

## 5. Migration

Each step is one commit, after the commit check, with every screen of the
key tour compared as text before and after in a scratch test. No step
changes what a person sees; where a step would, it stops and asks.

1. **Cells.** Add `width_of` and `fitted`; route `fit`, `fit_aligned`,
   `ljust`, `padded_to`, the format-width paddings, the two centering
   helpers, `Text::slice_cells` and `svg.rs` through them. Add the check
   that no line's width differs from what it was padded to.
2. **Viewport policy.** Add `first_shown` with both policies and its tests;
   replace the six centered copies and the six least-scroll copies one by
   one. `shown_around` and both `window_of_steps` go.
3. **Arms and junction.** Add `Weight`, `Arms`, `junction` and the canvas's
   arm layer, with tests. Move `statement_rule`, `strip_lines`' edges,
   `in_a_box`, `button_row`, `dialogs::box_lines`, then `tab_row`,
   `top_edge` and `joint` onto it, each in its own commit. Then the bespoke
   bodies' rules: `pattern_grid`, `rows_view`, `pattern_editor`,
   `one_row_editor`, Arrange's grid and frame, `main_page`, `scene_view`.
4. **Geometry and the trait.** Add `Size`, `Area`, `Room`, `Measured`, the
   `Node` trait and the `Line`, `Stack`, `Row` and `Frame` nodes, with unit
   tests. Nothing uses them yet.
5. **The dialogs onto the frame.** `dialog_box`, `framed_dialog`,
   `sized_contents`, `stacked` and `laid_over` become a `Frame` in a
   `Layer`. Dialogs are given the screen's height; a dialog taller than the
   screen keeps its edge. This is the first step that changes a screen, and
   only one that was wrong (a dialog taller than the screen); it waits for
   the user's yes (question 5).
6. **The grid.** Add `Grid` with shared tracks and header rows. Move the
   settings page's fields, then `table_row_line`, captioned rows, the
   statement table, the strip, the help dialog's columns, the grid picker
   and `beside_lines` onto it. `Drawn::TableRow`'s widths go.
7. **The viewport node.** Add `Viewport`, with its "n more" line. Move the
   tab box's row window, its column window and the page's window onto it;
   `BoxWindow`, `windowed_rows`, `shown_window` and `window_of_lines` go,
   and `FieldPage::draw` draws once.
8. **The map.** Have `arrange` fill the `Map`; move the settings page's
   keys onto it, then the list pages', then the dialogs'. The `Cell`
   fields go, page by page.
9. **The field dialogs.** New pattern, Import, Keyswitch and the keyswitch
   map built from the settings page's grid rows. This changes how New
   pattern shows a value (` 127 ` rather than `127`), so it waits for the
   user's yes (question 4).
10. **The bespoke bodies as `Custom` leaves.** Arrange, the pattern
    editor and the main screen are given an area and report their spots to
    the map; their scrolling goes through `first_shown`.
11. **The layout checks** over the key tour at 80x24 and 160x50, then the
    screen reader of the ideas file's step 3 on the map.

Steps 1 to 3 need no design decision and match the ideas file's step 1.
Steps 4 to 8 are its step 2's layout pass. Step 11 is its step 3.

## 6. Decisions

The user's answers to the questions this note first ended with:

1. The whole model is built: the low layer of section 4, and the standard
   widgets of section 7 on it.
2. A dialog taller than the screen keeps its edges and scrolls its list
   inside, never fewer than three rows.
3. Everything is consistent: the dialogs of fields draw a value as a
   settings page does, with a space each side.
4. Where a frame cannot show its fewest rows, the whole page scrolls.
5. A column's heading in a tab box stays bold text alone; no screen changes.
6. Where two frames meet with a mix of lines the box characters lack, the
   junction takes the nearest character, drawing as today.
7. Styles are named roles in one theme table, built with the widgets
   (`UX_DRAWING.md`, `DR12`), the table giving today's looks.
8. The goal is a library of standard widgets, every page built only from
   them (`DR11`), the low layer their machinery.
9. Every existing page is moved onto the widgets, and a new page, the song
   wizard's included, is built on them from its first line.
10. The pages move widget by widget: each widget built, then every page with
    a copy of it moved onto it at once.
11. Where pages do one thing differently, the way of `UX.md` and
    `UX_DRAWING.md` wins, else the Instrument page's, the model for how
    things work, else the most pages' way; each screen that changes is
    listed with its before and after.
12. The piano roll, Arrange and the pattern editor are made of widgets but
    do not change in how they look or behave.

## 7. The Widgets

Every page and dialog is built only from these. Each widget is one type in
its own file of `src/tracker/src/widgets/`, implementing one trait:

```rust
/// What every widget of the tracker does.
pub trait Widget {
    /// The size the widget takes in the room offered.
    fn measure(&self, room: Room) -> Measured;

    /// Draw the widget into its area, each piece by its role, and add to the
    /// map what it drew where.
    fn draw(&self, area: Area, canvas: &mut Canvas, map: &mut Map);

    /// The keys the widget offers where the cursor is, for the legend and F1.
    fn keys(&self) -> Vec<KeyItem>;

    /// Do what a key does to the widget, saying what it changed.
    fn press(&mut self, key: &KeyItem) -> Pressed;
}
```

`Pressed` says what a key did: nothing (the key passes to the widget's
holder), the cursor moved, the value changed (with the new value), or a
picker, a prompt or an editor is to open. A widget holds its value and its
cursor; a page reads the value back and writes it to the set. A bigger
widget holds smaller ones and forwards to them, which is how Rust does what
subclassing does elsewhere: a picker is a list in a dialog; a tab box is a
tab bar over a frame; a settings page is a stack of fields in a tab box.
Where a widget needs to behave differently on one page, it takes a setting
for it (how a list follows its cursor, whether a gauge shows its number),
never a copy.

The keys are those of `UX.md` and `UX_DRAWING.md`, and each widget has the
one binding class of `tables/keybindings.rs` for its keys (`S19`).

### 7.1 Values

| Widget | What it is | Keys | Settings | Today |
| --- | --- | --- | --- | --- |
| Label | a line of text by its role: label, value, heading, remark, refusal | none | its role | every field's label, the remarks under a settings page |
| Heading | a section's name, `+ Name` closed or `- Name` open where it opens | Space, ENTER toggle | opens or not | the rows view's sections, a tab column's heading |
| Name field | a thing's name | ENTER renames | none | every page's Name |
| Text field | a typed text | ENTER types, Bksp clears | its empty text | a set's Title, a scene's text fields |
| Number field | a whole number stepped or typed | `[` `]` step, ENTER types, Bksp gives back | lowest, highest, step, unit | Channel, Steps, Transpose |
| Length field | a length stepped or typed | as a number | longest | step sizes, gates |
| Choice field | a value from a list, `▾` after it, its value from above shown as such | `[` `]` step through the choices, ENTER opens the picker, Bksp gives back | the choices, their names, the value from above | every picker field |
| Toggle | `▣` on, `□` off | Space/ENTER | none | every on and off setting |
| Horizontal gauge | a continuous value as a bar, its number beside it | `[` `]` step, ENTER types | lowest, highest, step, unit, how the number is shown | the built-in synths' gauges |
| Vertical gauge | a value as a column of blocks | as the horizontal | as the horizontal, its height | the Degree gauge |
| Value from above | any field whose value may come from a scene, song or set, showing `(from scene)` and giving it back with Bksp | as the field it wraps | where it comes from | `(from scene)`, `(from song)` everywhere |

### 7.2 Actions

| Widget | What it is | Keys | Settings | Today |
| --- | --- | --- | --- | --- |
| Button | a key and a name; reverse video key, double-lined when chosen in a dialog | ENTER presses | its key, its name, its other name and the widest of them (Listen and Stop) | OK, CANCEL, Listen, Save, a page's buttons |
| Button row | buttons side by side, stacked where they do not fit | Left, Right move, ENTER presses | the gap | every dialog's answers, a settings page's buttons |

### 7.3 Grouping

| Widget | What it is | Keys | Settings | Today |
| --- | --- | --- | --- | --- |
| Field column | fields one under another, their labels as wide as the longest the column can show | Up, Down move | gaps after named fields | every settings page's fields |
| Tab bar | the tabs, the chosen one open into what is under it, `‹` `›` where they do not all fit | Left, Right on the bar, PgUp, PgDn anywhere | the tabs' names, which is chosen | the settings pages' tabs |
| Tab box | a tab bar over a frame holding each tab's columns, as tall as its tallest tab, scrolling inside where it does not fit, `◀ 1 more` and `3 more ▶` in its edge | as `UX_DRAWING.md`'s `SP3` | the tabs | the Instrument page, the clip, track and scene pages |
| Tree view | headings that open and close over their rows, remembered by name for the session | Space/ENTER on a heading, PgUp, PgDn between headings | which are open | the rows view of the pattern editor, the Advanced section |
| Frame | a box around a widget: light, heavy or double, with a title | none | its weight, its title | every box |
| Inset window | a read-only window over a page | its own key or ESC closes | its title | the read-only windows over a page |

### 7.4 Lists and pickers

| Widget | What it is | Keys | Settings | Today |
| --- | --- | --- | --- | --- |
| List | named rows with `▶` on the chosen, `+ (New)` last, Move mode, search with `/` | `UX.md`'s `K3`, `LS1` to `LS4` | which keys it offers, how it follows the cursor | the Patterns, Instruments, Scales, Songs, Grooves and Generators pages, the Open page |
| Table | a list of rows with columns, each column as wide as its widest possible value, a heading row | as the list, and Left, Right between cells | the columns | the Mod Matrix, the statement table, the keyswitch map |
| Picker | a list in a dialog, opening on the current choice, typing searches | Up, Down, ENTER picks, ESC cancels | its title, the choices, two columns where many | every choice dialog, the sound dialog |
| Grid picker | choices laid out as a grid, with pages | the arrows, Tab and Shift+Tab between pages | the grid | the root keyboard, the chord dialog's grids |
| Pick many | a list of toggles in a dialog | Space toggles, ENTER keeps | the choices | the hidden visualizers |
| Flyout | a second level of a picker drawn over it | as `PK6` | its choices | the chord dialog's Common |

### 7.5 Dialogs

| Widget | What it is | Keys | Settings | Today |
| --- | --- | --- | --- | --- |
| Dialog | a heavy frame over its page, its title the question, its lines, its buttons, scrolling inside where it is taller than the screen | as its parts' | its title, its lines, its buttons | every dialog |
| Confirm | a dialog of YES and NO | Left, Right, ENTER, ESC | opens on YES or NO, asks to confirm or to delete | every question |
| Prompt | a dialog with one text field | typing, ENTER, ESC | the kind of value typed | every rename and typed number |
| Message | a dialog with OK | ENTER, ESC | none | every notice |
| Field dialog | a dialog of fields drawn as a settings page draws them | as the fields' | its fields | New pattern, Import, Keyswitch, the keyswitch map |
| Help | the F1 list of keys in two columns | ENTER, ESC, F1 close | the page's keys | F1 everywhere |

### 7.6 The frame of every page

| Widget | What it is | Today |
| --- | --- | --- |
| Header | the page's title, the crumbs, the set's file and its unsaved mark, the theme stripe | every page's top lines |
| Status line | one dim line above the legend, amber for a refusal | every page |
| Legend | the keys where the cursor is, under a rule | every page |

### 7.7 The bespoke bodies, as widgets

Each is a widget of its own, built from the widgets above where it holds
them and drawing the rest through the shared canvas, frame and viewport,
and none changes in how it looks or behaves:

| Widget | Today |
| --- | --- |
| Step grid | the pattern grid, the one-row editors, the Draws strip |
| Piano roll | the pattern editor's roll |
| Arrange grid | the Arrange page's grid of tracks and scenes, with its cell frame and the details view |
| Scene view | Arrange's Scene View |
| Main screen | the main page's cells |
| Visualizer | each visualizer, drawing into its area |
| Title card | the start screen's title |
| Keyboard | the on-screen keyboard |

### 7.8 The low layer

Under the widgets, the machinery of section 4: one measure of cells
(`width_of`, `fitted`), the geometry (`Size`, `Area`, `Room`), the canvas
with its arms and the junction function, the viewport and its `first_shown`
with its two ways of following the cursor, the layout pass of measure and
draw, the map of what was drawn where, and the theme table of roles.

### 7.9 The order of building

1. The low layer: the cell measure's last users, the viewport, the arms and
   the junction, the frame, the geometry, the trait, the map, the theme
   table, each with its unit tests.
2. The widgets one by one, each moving every page that has a copy of it:
   the frame and the dialog first (a tall dialog keeps its edges), then the
   button and button row, the value widgets, the field column and tab box
   (the field dialogs moving with them), the tab bar, the tree view, the
   list, the table, the pickers, the inset window, and the page's header,
   status line and legend.
3. The bespoke bodies made widgets, each unchanged.
4. The layout checks over every page, and the screen reader on the map.

Every step is one commit, every screen of the key tour compared as text at
80x24 and 160x50 before and after; a screen that changes is a change the
decisions above make, listed with its before and after.

# Review of the terminal UI crate: where it is not object-oriented, and what to do about it

Written by a read-only subagent on 2026-12-01, before commit 50c71cd96. Nothing was edited, built or tested by it.
Every finding below was read in the code, none was run. All paths are under `src/tracker/src`, written here as
`SRC/...`. Crate total at the time: 74,322 lines. Line numbers are those of the tree as it stood then.

**How far the reading went.** Read in full or nearly: `ui/page.rs`, `ui/app.rs`, `ui/keys.rs`, `ui/offers.rs`,
`forms/nodes.rs`, `forms/handlers.rs`, `pages/field_page.rs`, `pages/list_page.rs`, all of `kit/`,
`presented/mod.rs`, `pages/arrange/{clip_page,scene_page,track_editor}.rs`, `widgets/mod.rs`,
`widgets/panels/tab_box/mod.rs`, `tables/keybindings/frameworks.rs`, dialogs `choice`, `confirm`, `message`,
`rename`, `new_pattern`. Read in part or by outline only: `pages/set/instrument/mod.rs`, `plugin_editor.rs`,
`tables/generator_views.rs`, `song_page.rs`, `instruments_page.rs`, `patterns_page.rs`, `one_row_editor.rs`,
`rows_view.rs`, `forms/drawing.rs`, and the other large files. Not read: `playback/` (apart from imports),
`testing/`, `document.rs`, `settings.rs`, `arrange_tabs.rs`, `file_page.rs`, `tab_box/{drawing,layout}.rs` bodies.
Split proposals for files only outlined are marked as such.

**The short version.** The complaint is accurate, and it has one root: on a settings page, a "field" is not an
object. It is one flat record (`Field`) with about twenty mostly public members, rebuilt from scratch several times
per key press, located by its position in a flattened list, and wired to its behavior by closures attached after it
is built. Almost every other kludge (index constants, answers by position, state smuggled through `Cell` and
`app.asking`, pages recognizing fields by label) follows from that. The in-progress rewrite (`kit/`, OTH-29) fixes
the declaration side for one page but still produces the same old `Field` records and so inherits the problem.

---

## A. The taxonomy as it is

| Kind of thing | Where it lives | What defines it | What is confused |
| --- | --- | --- | --- |
| Layer (what the app stacks) | `SRC/ui/page.rs:124` `enum Layer {Page, Dialog, NotPorted}` | enum over two trait objects | `NotPorted` is a page that got its own variant; `ui` imports it from `pages` |
| Page | `trait Page: Keyed` `SRC/ui/page.rs:195` | ~20 methods, most defaulted | A second trait, `Identity` (`:38`), repeats eight of them (name, class, crumbs, theme, caption, duration, follow_renames, still_exists). Generic pages forward one to the other by hand |
| Framework page (3 kinds) | `FieldPage<F: Form>` (`SRC/pages/field_page.rs`), `ListPage<L: Listing>` (`SRC/pages/list_page.rs`), `OneRowEditor<R: OneRow>` (`SRC/pages/one_row_editor.rs`) | A generic wrapper plus a "what the page says of itself" trait | Three traits with three different shapes for the same idea. `OneRow` does not use `Identity` and re-declares name/class/crumbs/caption/theme itself (`one_row_editor.rs:56-67`) |
| Settings page, new style | `trait SettingsPage` `SRC/kit/settings_page.rs`, blanket-implements `Form` | A `Layout` of settings names | A fourth trait layered on the third. One page uses it (ClipPage) |
| Bespoke page | ArrangePage, PatternEditor, MainPage, NotesPage, SceneView | Implements `Keyed` + `Page` directly, keys from an `Offers` table | Fine in principle |
| Dialog | `trait Dialog: Keyed`, 18 implementations in `SRC/dialogs/` | Draws its own box, answers with `Answer` | `Answer::Chosen(usize)` is a position, not a value |
| "Field" | `struct Field` `SRC/forms/nodes.rs:206` | One record for every row of a settings page | The word means three things: `forms::nodes::Field` (a drawn row), `kit::layout::Field` (a setting's name), and the controls in `widgets/controls/*_field.rs`. Buttons, headings, table rows, tab rows and strips are all "fields" too |
| Field's kind | `Kind` (`nodes.rs:58`) and `Drawn` (`nodes.rs:32`) | Two parallel enums on the same record | "What it is" and "how it is drawn" vary independently, so illegal pairs are representable and code asks `is_button()`, `is_heading()`, `is_table_row()`, `is_tab_row()`, `is_cells()` |
| Widget | `trait Widget` `SRC/widgets/mod.rs` (measure, draw, keys, press) | 26 implementations | The trait is never used as a trait: no `dyn Widget`, no generic over `Widget` anywhere in the crate. The largest widgets (TabBox, Table, ListTable, DialogFrame, Frame, Header, TabBar, FieldColumn) do not implement it |
| Control | `SRC/widgets/controls/` Toggle, Number, Choice, TypedText... | Implement `Widget` | On a settings page they are embedded inside `Kind` and used only for value arithmetic. `Toggle` is 15 lines of logic and returns `forms::nodes::Edit`, so a low-level control depends on the form layer above it |
| Key binding | `static Binding` in CamelCase modules under `SRC/tables/keybindings/` | Identity is the address of the static (`std::ptr::eq`) | Modules stand in for classes. Two names for one static (`ALONG_BUTTONS`, `ALONG_CELLS` are both `SELECT`, `frameworks.rs:183-184`) |
| "Offer" (key + when + what it does) | Five separate types | See B4 | Same idea five times, not interchangeable |
| Owner of a setting | `enum Owner {Track, Scene, Clip}` `SRC/kit/owner.rs` | enum | 3 of the 7 owners the design names. A scene is identified by its index |
| "Table" | `SRC/tables/` (static data), `widgets/panels/table.rs` (a drawn table), "offers table", "key table" | — | Four meanings |
| "Row" | list row (`type Row = (String, Vec<String>)`), pattern row, `RowOffer` in `list_page.rs` and a different `RowOffer` in `rows_view.rs:1110`, `OneRow` | — | Two unrelated types share the name `RowOffer` |
| "Place" | `Place` in `arrange_page/mod.rs:61`, `whole_pattern.rs:53`, `RollPlace` twice (`scene_view.rs:230`, `pattern_editor/mod.rs:1974`), `RowPlace`, `FieldPlace`, `TablePlace`, `SpotPlace`, and `place: usize` everywhere meaning "index" | — | "place" is the crate's word for an integer index; it hides how much indexing there is |

Synonyms worth settling: form / settings page / field page (one thing); "view" (a generator's page description in
`tables/generator_views.rs`, `SceneView` a panel, `rows_view` a mode of the pattern editor); "kit" / "forms" /
"presented" (three top-level folders that together are "the settings-page machinery").

---

## B. The kludges, ranked by damage

### B1. A field is a rebuilt record found by position, not an object that lives

**What it is.** `FieldPage::shown()` (`SRC/pages/field_page.rs:623`) calls the page's `form(app)`, which builds
every field of the page from scratch, then flattens tabs and columns into one `Vec<Field>` and inserts a synthetic
"tab row" field. It is called from `keys()`, `press()`, `settle()`, `drawn_lines()`, `cursor_place()`,
`apply_edit()` and `page_through_tabs()`, so the whole page is rebuilt several times per key. The cursor is a single
integer into that flat list. Everything is then recovered by arithmetic:

- a position inside a tab box is `row + 1 + here` (`field_page.rs:719-739`);
- the buttons are "the trailing run of fields that are buttons" (`:367-376`);
- settings inside a box are skipped by a count (`:977-985`);
- the gap under the Name field is found by `place == 0 && field.label == labels::MSG_NAME_LABEL` (`:1092-1101`),
  which is identity by shown text;
- the test tour identifies the cursor's field by a string glued from kind, tab label and field label (`:381-408`);
- a dialog remembers which field opened it as `asking: Option<(Cursor, Asking)>`, a saved index (`:217-234`), and
  `apply_edit` rebuilds the form to find that field again (`:584-595`).

This is the same disease as the removed `usize` ids, one level down: the id is now "index in a list recomputed each
time".

**How widespread.** All ten settings pages (every `impl Form`), plus the kit path, which also ends in `Vec<Node>`.
`kit/settings_page.rs:63-69` rebuilds the whole layout to rename; `kit/name_list.rs:186` rebuilds it to carry a row.

**Why it hurts.** Nothing can hold state, so state goes into side channels (B3). Any change in what a page shows
between two rebuilds silently moves the cursor to a different field. A reader cannot follow "what happens when I
press ENTER on Groove" without tracing five rebuilds.

**Ordinary shape.** Build the tree once when the page opens; each node is an object that keeps its own cursor and
reads its value from the document when drawn.

```rust
trait Widget {
    fn draw(&self, app: &App, area: Area, canvas: &mut Canvas);
    fn keys(&self, app: &App) -> Vec<KeyItem>;
    fn press(&mut self, app: &mut App, key: &KeyItem) -> Pressed;
}
struct SettingsPage { name: NameField, tabs: TabBox, buttons: ButtonRow, focus: Focus }
enum Focus { Name, Tabs, Buttons }          // not a usize
```

A dialog opened by a field hands its answer to a closure or to the field's own handle, not to "field number 7".

### B2. `Field` is one god record with two kind enums and public members

**What it is.** `struct Field` (`SRC/forms/nodes.rs:206-235`): label, shown_label, value, `kind`, `drawn`, adjusts,
enters, `enter_what: String`, clears, clear_what, key_name, `cells: Vec<Field>`, stepped_cells,
`writes: Option<String>`, title, remark, types_with_space, `list_place: Option<usize>`, ends_a_list, handlers.
Symptoms:

- `Field::pressed` is an if-chain over bindings (`:742`); `Field::written` matches the pair (edit, kind)
  (`:619-630`); drawing is a `match &field.drawn` in a different file (`SRC/forms/drawing.rs:60-114`).
- Whether a field shows the picker mark is decided by comparing a legend word:
  `field.enter_what == legends::What::CHOOSE` at `forms/drawing.rs:109,158,206,237` and
  `widgets/panels/tab_box/drawing.rs:566`. A string in the legend decides the drawing.
- Builder methods that do nothing for the wrong kind (`.with_strides` `:436`, `.with_names` `:593`).
- Members written from outside after construction: `kit/name_list.rs:73-80`, `kit/built.rs:179-188,261`;
  `dialog.list.headings = headings` (`field_page.rs:515`); `tab.top = top` (`pages/set/instrument/engine.rs:68`).
- Pages find their own fields by label: `engine.rs:40-63` builds all "sending" fields, then keeps those whose
  `label` is in a list of label constants chosen by engine.

**Why it hurts.** Adding a new kind of row means touching the record, both enums, the drawing match, the press
chain, the predicates and the page framework. That is exactly what a trait prevents.

**Ordinary shape.** One type per control, each in its own file, each implementing the widget trait and owning its
drawing and keys: `ToggleField`, `NumberField`, `ChoiceField`, `TextField`, `Button`, `SectionHeading`, `CellRow`,
`TableRow`. The types already exist in `SRC/widgets/controls/`; they are just not in charge. `Kind`, `Drawn` and the
predicates disappear.

### B3. State smuggled sideways because objects cannot hold it

- `App.asking: Option<Edit>` (`SRC/ui/app.rs:139`) is a mailbox: a field's closure writes a question into the
  application (`nodes.rs:357,365,386`; `kit/built.rs:188`) and the page drains it afterward
  (`field_page.rs:468,592`). The return value of the key press is where that belongs.
- `FormState` holds six `Cell`s written while drawing and read by the next key (`field_page.rs:159-167`: cursor,
  cell, box_width, stacked_buttons, first_line, first_box_row). This is the exact thing the project's own rule DR6
  ("drawing stores nothing the keys read") and WIDGET_MODEL rule 7 forbid. Same pattern: `scene_view.rs:253-259`,
  `arrange_page/mod.rs:167-172`, `pattern_editor/mod.rs:102-113,173-174`, `kit/name_list.rs:130-131`.
- `Rc<RefCell<Option<String>>>` "going_to" shared between a page and its dialogs' closures
  (`generators_page.rs:202`, `patterns_page.rs:89-91`) so that a dialog can tell the page where to put the cursor.
- `Session.chosen_tabs: HashMap<String, String>` (`app.rs:78`) keys the chosen tab by the page's name string and
  stores the tab's shown label; `PatternsPage::chosen` converts its enum of tabs to labels, looks the label up, and
  converts back by position (`patterns_page.rs:157-166`). Open sections are likewise keyed by heading label.
- `App.listening_from: Option<usize>` tracks a preview by stack depth (`app.rs:306, 391-404`).

**Ordinary shape.** `press` returns what happened (`Pressed::Ask(Question)`, `Pressed::Changed`), layout results are
returned by a `layout(area) -> Laid` step and kept in the widget, and remembered tabs are a typed value owned by the
page (`Session` can store them per page type through a small trait, not by label).

### B4. Five incompatible copies of "a key, when it applies, what it does", plus if-ladders

| Type | Where | Signature differences |
| --- | --- | --- |
| `Offer<P>` | `SRC/ui/offers.rs` | `when(&P,&App)`, `act(&mut P,&mut App,&KeyItem,&str)` |
| `OwnOffer<F>` | `field_page.rs:300` | `on(&F,&App,Option<&Field>)` |
| `RowOffer<L>` | `list_page.rs:184` | per list row |
| `StepOffer<R>` | `one_row_editor.rs:44` | adds the step |
| `RowOffer` (a different one) | `rows_view.rs:1110` | adds `shown` |
| `EverywhereAnswer` | `app.rs:269` | with an "Unanswered" case for a binding the table forgot (`:255-260`) |

About 300 offer entries crate-wide (arrange 48, pattern editor 35, rows view 24, sound dialog 21, main 18, notes
16...).

**Verdict on the table itself.** For bespoke screens (Arrange, pattern editor, rows view, chord dialog) the offers
table is the right tool and should stay: it keeps the key, its condition and its action in one row, and the legend
is derived from it. `rows_view.rs:1165-1320`, one table per kind of row, is a good example; turn `RowKind` plus nine
tables into nine small types behind one trait only if the tables keep growing. What is wrong is (a) five copies, and
(b) that the three framework pages do not use it for their own keys: `FieldPage::keys()` is a 75-line if-ladder
(`field_page.rs:1180-1253`) and `press()` a 14-branch chain of `item.is(...)` (`:1255-1302`); 15 such tests in
`field_page.rs`, 17 in `list_page.rs`, 9 in `one_row_editor.rs`.

**Ordinary shape.** One generic `Offer<Target, Context = ()>`; the context carries the row, step or field. On
settings pages most of it vanishes because each control answers its own keys.

### B5. Answers and dialog parts by position

- `enum Answer {Chosen(usize), Typed(String), Picked(Vec<String>)}` (`SRC/dialogs/mod.rs:47`); 27 sites match
  `Answer::Chosen(place)` and index back into the list they offered, for example `INSTRUMENT_ROLES[*place]`
  (`instruments_page.rs:166-168`). `Pressed::Chose(usize)` in the widget trait does the same.
- `Edit::AskChoice{options, current, choices}` carries two parallel lists (shown text and stored value) and
  `AskGrid{pages: Vec<(Option<String>, Vec<Vec<GridCell>>)>}`, `AskSound{top: Vec<(String,usize)>, ...}`,
  `AskGrouped{headings: Vec<usize>}` (`nodes.rs:80-130`). For the sound picker the page fabricates the strings
  "0".."n" as choices so that the position can be mapped back (`field_page.rs:531-548`).
- Index constants naming a dialog's rows, lists and buttons: `confirm.rs:20-21` (YES=0, NO=1), `quit.rs:22-24`,
  `new_pattern.rs:30-38` with parallel `labels`/`values()` zipped (`:92-125`) and "on the buttons" defined as "row is
  neither field" (`:231`), `import.rs:41-59`, `chord.rs:40-49`, `keyswitch_map.rs:44-47`, `chords_editor.rs:38-44`,
  `arrange_page/mod.rs:55-56`, `clip_page.rs:402` (`ADD_EXISTING = 0`). About 14 files.
- Sentinels: empty string means "from above" (`kit/pickers.rs:14`) and "the button row" (`patterns_page.rs:72`); a
  name starting with `(` means "not a name" (`instrument/mod.rs:171-183`); `None` in `Vec<Option<Row>>` means the
  "+ (New)" row (`list_page.rs`); a CC source is the string `"cc74"` parsed by prefix (`instrument/mod.rs:98-108`);
  a General MIDI sound travels as text and is parsed back to a number (`:398-400`); the shown text `(none)` is
  compared to decide what to store (`scene_page.rs:454`, `song_page.rs:487,495`, `file_page.rs:101`,
  `plugin_editor.rs:157,953`).

**This contradicts OTH-29.15** ("a picker answers a value, never a position").

**Ordinary shape.** A picker is generic over what it offers and returns the item:

```rust
struct Choice<T> { shown: String, value: T }
ChoiceDialog::ask(title, choices, current, |app, role: InstrumentRole| add_instrument(app, role));
enum QuitAnswer { QuitWithoutSaving, SaveThenQuit, Cancel }
enum Inherited<T> { FromAbove, Own(T) }      // replaces "" and "(none)"
enum ListRow<T> { Item(T), New }
```

### B6. A value changes type three or four times between the key and the set

`Edit` (`nodes.rs:80`) mixes three things in one enum: values (Toggle, Number, Choice, Text, Picked), events (Clear,
Adjust, Enter) and requests for a dialog (AskNumber, AskChoice, AskText, AskGrid, AskSound, AskMany, AskGrouped).
`Change` (`SRC/forms/handlers.rs`) duplicates the value half, with conversions both ways (`:65`, `:119`). `Handlers`
holds five `Rc<dyn Fn>` closures and a fallback `Unhandled(Box<Edit>)` to a third storing path, `Form::store`. So
there are three ways to store a setting on one page (closure per field, `.writing(name)` then `store`, kit's
`Stored`). `kit/built.rs:58-65` silently ignores Stepped, Typed and Picked changes.

Contradicts OTH-29.14 (a key gives one of a value, a question or a refusal).

**Ordinary shape.** `enum Pressed { Ignored, Changed, Ask(Question), Refused(String) }`; the control holds a
`Setting` handle and writes the typed value itself.

### B7. Tables interpreted far from the data, where a trait is missing

- **Generator pages.** `SRC/tables/generator_views.rs` (1,010 lines) declares `enum SettingView` with 17 variants;
  `plugin_editor.rs` interprets it in three separate matches that must stay in step: `view_fields` (`:753-805`),
  `view_write` (`:117-218`) and `setting_name`, plus conditions as strings (`When { when: &str }`, tested in `holds`,
  `:444`). 45 mentions of `SettingView::` in that one file. The `Made` builder is about 850 lines (`:279-1130`). This
  is the textbook case for a trait: `trait SettingView { fn fields(&self, cx) -> ...; fn write(&self, edit) -> ...; }`
  with one small type per view, each in its own file. The declarative table of which generator shows which views is
  fine and should stay.
- **Musician kinds.** `MUSICIAN_KINDS: &[(&str, bool, &str, &str)]` (`tables/choices.rs:587`) read by `.1` and
  destructuring (`plugin_editor.rs:416-447`). Needs a struct with named members. Also
  `DOUBLED_NOTES: &[(&str, i64, Option<i64>, i64)]` (`choices.rs:716`), `ReadyBar` tuple type (`:28`),
  `Strides = (&[(i64,i64)], i64)` (`widgets/controls/number_field.rs:15`), `Sound = (String, usize)`, `GridPage`,
  `Row`. About 14 static tables of string tuples in the crate.
- **`Presentation`** (`SRC/kit/presentation.rs`): a 14-member record of function pointers per setting, found by
  linear search on the setting's name (`presented/mod.rs`). This is a hand-written virtual table. A trait with
  defaults, one small type per presented setting, says the same thing and lets the compiler check it.
- **Instrument page `Write`** (`instrument/mod.rs:210-228`): an 11-variant address enum attached to fields after
  they are built (`Wiring.wired`, `:263`), then `edit_write` special-cases by comparing addresses (`:312-352`). A
  reasonable idea (a typed address of a setting) used as a patch; it should become the `Setting` handle each control
  holds.
- **Key classes.** Fine as data, but see C5.
- **`EVERYWHERE_ANSWERS`** (`app.rs:269`): put the action on the binding's entry so that a binding without an action
  cannot exist.

### B8. Traits with wide, defaulted contracts serving one page each

One-page or two-page hooks found:

| Trait | Hook | Only used by |
| --- | --- | --- |
| `Page` | launch_visualizer, frame_interval, over_screen | ArrangePage (`arrange_page/mod.rs:1232,1236,1245`) |
| `Page` | resting_status | OneRowEditor, PatternEditor |
| `Page` | go_to_row | ListPage, OneRowEditor |
| `Page` | shows_legend | no overrider found |
| `Form` | edited_kind | PluginEditor (`:1324`) |
| `Form` | headings_apart | DrawsPage (`:378`) |
| `Form` | slot_keys | PluginEditor, DrawsPage |
| `Form` | carrying, cursor_follows | kit only (ClipPage) |
| `Form` | store | ScenePage, kit |
| `Listing` | is_current, delete_refusal | SongsPage |
| `Listing` | lines_above, name_column_width | OpenPage |
| `Listing` | tabs, tab_offers, every_row, tab_of, row_style | PatternsPage |
| `Listing` | going_to | GeneratorsPage, PatternsPage |
| `Listing` | carries_rows, carry_row | GeneratorListPage, ChainEditor |

`Listing` has about 20 hooks; `row_style` returns a style as a `String`. These are the framework growing an `if`
for each page. With composition the page that needs tabs composes a `TabBar` over a `List`; the framework needs no
hook. The visualizer hooks belong in a small separate trait (`Animated`) that the app asks for.

### B9. The same behavior written twice

- Move mode (pick up, carry, drop) exists in `list_page.rs` (`moving`, `carried`, two near-duplicate branches at
  `:591-626`) and again in `kit/name_list.rs` (`Moving`, free functions `is_moving/pick_up/carry/put_down`), and a
  third `enum Moving` in `arrange_page/mod.rs:105`.
- `Identity` vs `Page` (see A); the caption fallback is copied at `field_page.rs:1332-1340` and
  `list_page.rs:827-835`.
- "Scene name or its default": `clip_page.rs:291-300`, `scene_page.rs:81-90`, `track_editor.rs:116-121`,
  `arrange_page::scene_name`.
- Groove "from above" display: `scene_page.rs:421-437` vs `track_editor.rs:270-293` (and within the latter,
  `:272-276` vs `:295-299`).
- `ask_song_name` and `ask_rename` (`dialogs/rename.rs:33-60` vs `:63-92`).
- `NewPatternDialog` draws its own fields by hand instead of using the field controls; the "field dialog" of
  WIDGET_MODEL is not built.

### B10. The new `kit` path: right direction, same foundation

What is good: a page declares settings by name and the control, range and choices come from the schema
(`kit/built.rs:331-354`). Keep that.

What is weak:

- It still emits `nodes::Field` and patches handlers on afterward, so B1–B3 all remain.
- `Owner` is an enum that gets erased and re-matched: page functions take `&Owner` and start with
  `let Owner::Clip(index, track) = owner else { return }`, six times in `clip_page.rs`
  (`:222, 304, 371, 385, 449, 478`). An `else { return }` that can never be taken is a type the compiler was not
  told about. Make `Owner` a trait (`SettingsOwner`) implemented by `TrackRef`, `SceneRef`, `ClipRef`, and make the
  page generic or hold its concrete owner.
- `Scene(usize)` identifies a scene by position, which breaks under reordering or undo.
- `Tab::Made(tab_box::Tab)` is an escape hatch that keeps the old path alive indefinitely.
- kit imports upward from `pages::field_page` (`settings_page.rs:13`, `built.rs:25`, `name_list.rs:19`).
- `Button{face: nodes::Field, press: fn}` wraps the god record again.

### B11. Identity by name string

`fn name(&self) -> &'static str` returning a literal such as `"ClipPage"` is implemented in about 50 files. It is
used as a session key (B3) and to test "is the top page Arrange" (`ui/startup.rs:121`, `ui/terminal.rs:91`). Low
damage, but it is the reason `ui` must know page names. `std::any::type_name` or an enum of page kinds would do;
better, remove the two uses.

### Things that are fine and should be left alone

- The offers tables on bespoke pages (B4).
- Bindings as statics with a name and legend word; identity by address is acceptable once aliases are gone.
- `TableColumn` as a plain record (`instruments_page.rs:30-55`).
- The static table of which generator shows which views; the ready-made bars and progressions in
  `tables/choices.rs` (data really is data), apart from the tuple rows.
- `dialogs/` not importing `pages/`; `tables/` importing nothing above it.
- `Request` queue in `App` (Open, Back, Renamed, CursorTo, Answer): an ordinary and readable way to let a page ask
  the app for navigation.

---

## C. Boilerplate shapes

Line savings are estimates from the shapes counted, not measured.

| # | Shape | Count and examples | The one abstraction | Est. lines saved |
| --- | --- | --- | --- | --- |
| C1 | Per-setting helper functions on old-style pages: `change_x`, `x_asked`, `x_handled`, `write_x` | 77 such functions: `song_page.rs` 17, `track_editor.rs` 17 (`:514-563`, `:652-714`), `scene_page.rs` 9 (`:452-522`), `file_page.rs` 8, `draws_page.rs` 7, `scale_page.rs` 4 | A control bound to a setting handle (what kit starts) | 1,200–1,800 |
| C2 | `Field::custom(..).with_adjust().with_enter(..).with_clear(..).on_change(..).asks(..).on_clear(..)` chains | `song_page.rs:123-172` (five in a row), `scene_page.rs:140-174`, `plugin_editor.rs:475-486`. Also breaks the project's own rule S8 (no chained builders) | Same as C1 | counted in C1 |
| C3 | Dialog skeleton: `name()` literal, `class()`, `box_lines` = order keys + `DialogFrame::titled(..).drawn(width)`, and `match self.then { Some => then(..), None => app.answer(..) }` | 18 dialogs; `choice.rs:36-43,85-95`, `confirm.rs:96-110`, `message.rs:54-66`, `new_pattern.rs:168-178` | A `DialogFrame<Body: Widget>` that owns title, buttons, frame and the `then` callback; a dialog supplies its body | 400–600 |
| C4 | Identity forwarding and `impl Identity` blocks (name, class, crumbs, theme, caption) | ~30 pages; `clip_page.rs:318-367` (50 lines), `field_page.rs:1305-1345`, `list_page.rs:813-858`; caption built from `MSG_EDITING_CAPTION` per page (`clip_page.rs:340`, `scene_page.rs:315`, `track_editor.rs:184`) | Merge `Identity` into `Page`; one `PageHeader { crumbs, caption, theme, class }` value a page returns | 500–700 |
| C5 | Key classes: `IN_HELP` and `IN_LEGEND` typed as two lists (usually identical), `EVERYWHERE` restated | 279 lines of these declarations; `EVERYWHERE` restated 35 times; `NamedListPage` is a full copy of `ListPage` (`frameworks.rs:106-169` vs `:52-90`) | One list per class with a per-entry flag, classes that include other classes (OTH-29.17 already says this) | 250–350 |
| C6 | `let Owner::Clip(..) = owner else { return }` | 6 in the one converted page; will multiply per converted page | Typed owner (B10) | small now; prevents growth |
| C7 | Wrapping every field: `.map(|field| Node::Field(Box::new(field)))`, `TabColumn::new(None, fields)`, then `tab.top = ...` | every `impl Form` | Widgets composed directly | 100–200 |
| C8 | Dialog index constants and their matches | ~14 files (B5) | Enums for focus and answers | 150–250, and removes a class of bug |
| C9 | Tests that find a field by label in the rebuilt list (`.find(|field| field.label == ...)`) | `instrument/tests.rs` (1,274 lines; lines 108, 188, 360, 374, 386, 734, 861) | The shared screen reader the project's T19 already requires | not estimated |

Total plausible reduction in `pages/` + `forms/` + `kit/` + `dialogs/`: roughly 3,000–4,500 lines, most of it from
C1/C2 once controls bind to settings and hold their own state. The bigger gain is `field_page.rs` (1,345 lines)
shrinking to a few hundred, because cursor arithmetic moves into the containers.

---

## D. Layering violations

The design (OTH-29.18) says layers run one way and no page uses a sibling page. As found:

| From | Imports upward | Where | Fix |
| --- | --- | --- | --- |
| `ui` | `pages` (MainPage, OpenPage, NotPorted, `listening`, `rows_view::OPEN_AT_START`, `grooves_page::is_factory`) and `dialogs` | `ui/app.rs:10-21`, `ui/page.rs:10-13`, `ui/startup.rs:13-15`, `ui/terminal.rs:24`, `ui/everywhere.rs:14` | Split `ui` into a low "terminal + text + style" layer and a top "app shell" layer that is allowed to know pages |
| `widgets` | `forms::nodes::{Field, Edit, GridCell, Kind}`, `forms::drawing` | `controls/{number_field,choice_field,toggle,text_field}.rs:7-8`, `panels/grid_picker.rs:8`, `panels/field_column.rs:7-8`, `panels/tab_box/mod.rs:17`, `tab_box/drawing.rs:13-15,561` | Controls return their own result type; `Field` goes away |
| `widgets` | `pages::pattern::pattern_grid` | `grids/roll_grid.rs:8`, `grids/step_grid.rs:8` | Move `pattern_grid` (and `CELL_WIDTH`) into `widgets/grids` |
| `forms` | `dialogs::MessageDialog`; `pages::pattern::statements` | `forms/nodes.rs:14`; `forms/drawing.rs:120` | Return a refusal; move the statement row to the pattern area |
| `kit` | `pages::field_page::{Form, Node, OwnOffer, OwnKey}` | `kit/settings_page.rs:13`, `built.rs:25`, `name_list.rs:19` | The page framework belongs below pages, in one folder with kit |
| `music` | `pages::set::scale_page::scale_notes` | `music/heard_chords.rs:25` | Move `scale_notes` to `music` |
| `playback` | `dialogs` | `exporting.rs:16`, `silent_instruments.rs:17` | Return a result; the page shows the dialog |
| `presented` | `dialogs` | `presented/clip.rs:18` | Return a question |

Sibling pages, circular: `arrange` imports `generators` (`arrange_tabs.rs:25` uses `plugin_editor::Made`) and
`generators` imports `arrange` (`generator_home.rs:16`). `set/instrument` imports
`arrange_tabs::{chosen_name, name_or_above_asked}` (`instrument/mod.rs:63`, `pickers.rs:17`). `pattern` imports
`set::scale_page`. Several areas import `pattern::pattern_grid::CELL_WIDTH`. Other pages import helpers out of
`plugin_editor` (`caption_word`, `ROMAN_NUMERALS`, `octave_limits`, `view_write`, `open_row_editor`). In every case
the fix is the same: the shared helper is not a page and moves down a layer (music helpers to `music`, "name or from
above" pickers to the settings machinery, the generator-settings builder to its own module).

`ui/page.rs:449-458` compares section name strings to decide whether a page's thing still exists; that knowledge
belongs to the page.

Clean: `dialogs` and `testing` do not import `pages`; `tables` imports nothing above.

---

## E. File sizes and splits

### Every file over 500 lines

| Lines | File (under `SRC/`) | Note |
| --- | --- | --- |
| 2546 | pages/pattern/pattern_editor/mod.rs | |
| 2261 | pages/pattern/rows_view.rs | |
| 1823 | pages/arrange/arrange_page/mod.rs | tests from 1361 |
| 1536 | pages/generators/plugin_editor.rs | |
| 1345 | pages/field_page.rs | |
| 1274 | pages/set/instrument/tests.rs | all tests |
| 1072 | pages/pattern/whole_pattern.rs | |
| 1070 | pages/set/instrument/mod.rs | |
| 1069 | playback/realtime/transport.rs | not reviewed |
| 1064 | pages/arrange/scene_view.rs | |
| 1010 | tables/generator_views.rs | |
| 976 | pages/arrange/clip_page.rs | tests from 504 |
| 936 | pages/arrange/track_editor.rs | tests from 723 |
| 933 | pages/generators/chords_editor.rs | |
| 928 | playback/realtime/preview.rs | not reviewed |
| 920 | playback/realtime/player.rs | not reviewed |
| 896 | pages/list_page.rs | |
| 822 | tables/choices.rs | |
| 813 | widgets/panels/tab_box/drawing.rs | tests from 665 |
| 800 | forms/nodes.rs | |
| 799 | dialogs/chord.rs | |
| 796 | named_edits.rs | |
| 731 | tables/keybindings/set.rs | |
| 673 | tables/keybindings/dialogs.rs | |
| 664 | pages/set/file_page.rs | tests from 516 |
| 660 | tables/keybindings/pattern.rs | |
| 655 | pages/arrange/scene_page.rs | tests from 524 |
| 653 | ui/app.rs | |
| 590 | pages/set/instrument/matrix.rs | |
| 587 | dialogs/sound.rs | |
| 582 | testing/tour.rs | |
| 567 | pages/main_page.rs | |
| 563 | playback/wav.rs | |
| 561 | music/heard_chords.rs | |
| 557 | pages/set/song_page.rs | tests from 527 |
| 545 | pages/arrange/arrange_page/edits.rs | |
| 544 | pages/pattern/patterns_page.rs | tests from 478 |
| 531 | dialogs/import.rs | |
| 529 | pages/set/notes_page.rs | |
| 529 | pages/arrange/details.rs | |
| 518 | music/chord_text.rs | |

An easy first step that changes no behavior: move inline test modules to sibling `tests.rs` files. That alone takes
`clip_page.rs`, `track_editor.rs`, `file_page.rs`, `scene_page.rs`, `song_page.rs`, `patterns_page.rs` and
`tab_box/drawing.rs` under 500–725 lines, and `arrange_page/mod.rs` to about 1,360.

### The twelve largest: what is mixed, how to split

1. **`pattern_editor/mod.rs` (2546)** — by outline: window and two cursors (`RowsCursor`, `RollCursor`,
   `:84-170`), the piano-roll view (`Roll`, `:187-500`), the page proper in five separate `impl` blocks (`:501`,
   `:1651`, `:1933`, `:1984`), an empty `impl PatternEditor {}` at `:1472`. Split: `cursor.rs`, `roll_view.rs` (the
   roll as a widget with its own cursor), `rows_mode.rs`, `roll_mode.rs`, `asking.rs` (dialogs it opens), `page.rs`
   (Keyed + Page). The `View` enum with a cursor per view is two widgets wanting to exist.
2. **`rows_view.rs` (2261)** — `Rows` reading and drawing (`:83-993`), `GridView` drawing (`:994`),
   `RowEdit`/`RowAsking` (`:1024-1080`), `RowKind` and nine offers tables (`:1083-1420`), key handling
   (`:1421-1876`), statements (`:1877-2094`). Split into `rows/{rows.rs, drawing.rs, edit.rs,
   kinds/{degree,octave,cycle,toggle,keyswitch,chord,gate,number,statement}.rs, statements.rs}`.
3. **`arrange_page/mod.rs` (1823)** — already has seven submodules; the 880-line `impl ArrangePage` (`:247-1123`)
   still mixes drawing the grid, details panel, layout Cells and moving. Split out `drawing.rs`,
   `details_panel.rs`, `moving.rs`, `tests.rs`.
4. **`plugin_editor.rs` (1536)** — four subjects: how a view writes (`:117-218`), the `Made` builder (`:279-1130`),
   music helpers (roman numerals, `:1132-1180`), the page (`:1213-1530`). Split:
   `generators/views/{mod.rs + one file per view kind}` (with the trait from B7), `music/roman_numerals.rs`,
   `generators/musician.rs`, `generators/generator_page.rs`.
5. **`field_page.rs` (1345)** — the `Form` trait, `FormState`, asking and answering, cursor movement in and out of
   the tab box, drawing, keys. Under the B1 shape most of it dissolves; meanwhile split `form.rs` (trait),
   `asking.rs`, `cursor.rs`, `drawing.rs`, `keys.rs`.
6. **`instrument/tests.rs` (1274)** — split by tab (engine, oscillators, filter, effects, matrix) to sit beside each
   tab's file.
7. **`whole_pattern.rs` (1072)** — outline only: whole-pattern operations (`mod munge`, `:66-327`), reconfiguring
   dialogs (`:328-`), direction and group pickers (`:567`, `:667`). Split `munge.rs` (musical operations, arguably
   in `music/`), `reconfigure.rs`, `pickers.rs`.
8. **`instrument/mod.rs` (1070)** — the `Write` address and `Wiring` (`:210-413`), choice lists and name helpers
   (`:84-200`), sound families (`:887`), the page. Split `write.rs`, `choices.rs`, `sounds.rs`, `page.rs`.
9. **`transport.rs` (1069)** — not reviewed; no proposal.
10. **`scene_view.rs` (1064)** — outline only: roll rows and room (`:140-240`), the view with cache and Cells
    (`:248-262`), keys, a 600-line `impl` (`:306-908`). Split `roll_rows.rs`, `layout.rs`, `drawing.rs`, `keys.rs`.
11. **`tables/generator_views.rs` (1010)** — the view types (`:1-170`) and then one static description per
    generator. Split one file per generator under `generators/descriptions/`, which also puts each generator's page
    description next to its row editor (the project's own S22, self-contained components).
12. **`clip_page.rs` (976)** — 500 lines are tests; move them out. The remaining 500 are acceptable once C4 and C6
    are gone.

Also worth splitting though smaller: `list_page.rs` (trait, shared keys, move mode, tabs, drawing),
`tables/choices.rs` (visualizer names, ready bars, progressions, musician tables and scale categories are five
unrelated subjects), `forms/nodes.rs`.

---

## F. Proposed directory tree

Names inside the code are the implementer's to choose under the project's rules; these are descriptive. The order is
the layering: each folder uses only folders above it in this list.

```
src/tracker/src/
  text/                 styled text, widths, padding, themes, SVG output  (from ui/text, style, themes, svg, drawing)
  keys/                 Binding, KeyClass, KeyItem, the one Offer type, stepping
    bindings/           one file per class of keys (from tables/keybindings; "tables" says nothing)
  music/                chord text, heard chords, scale notes, roman numerals, whole-pattern operations
  document/             the set being edited: document.rs, history.rs, named_edits.rs, uses.rs, new_set.rs
  playback/             unchanged, minus its dialog imports
  widgets/
    core/               the Widget trait, Area/Size, Map of what was drawn, viewport, frame, boxes
    controls/           one file per control: toggle, number, choice, text, button, heading, gauges, label
    containers/         column, row, tab_box/, tab_bar, table, list, tree, inset window
    grids/              step, roll, row, key, keyboard, arrange, scene roll, pattern_grid (moved from pages)
    chrome/             header, legend, status line, key columns, title card
  settings_ui/          replaces forms/ + kit/ + presented/: everything that turns a setting into a control
    owner.rs            the owner trait and TrackRef, SceneRef, ClipRef, ...
    bound/              one file per bound control (toggle, number, choice, name, inherited choice)
    presented/          one file per setting that shows differently from its schema
    name_list.rs        a list of names with add, move and open
    pickers.rs          "name or from above" pickers (today in arrange_tabs and kit)
  dialogs/
    frame.rs            the one dialog frame with buttons and the answer callback
    simple/             message, confirm, quit, prompt, rename
    pickers/            choice, grid choice, grouped choice, pick many, sound, chord
    forms/              new pattern, import, keyswitch, keyswitch map
  page_kinds/           the reusable pages (today pages/field_page, list_page, one_row_editor)
    settings_page/      page, focus, asking
    list_page/          listing trait, shared keys, tabs, move mode (the single copy)
    row_editor/
  pages/
    main/  arrange/  pattern/  generators/  set/     as now, none importing a sibling
      generators/views/         one file per kind of generator setting view
      generators/descriptions/  one file per generator
      set/instrument/tabs/      engine, oscillators, filter, amp, envelopes, lfos, matrix, effects
  app/                  the shell: App, Session, page stack, requests, everywhere keys, startup, terminal loop
  testing/              screen reader, tour
```

On `kit`: it reads as "drum kit" in a music program; it and `forms` and `presented` are one subject and should be
one folder named for that subject. `tables` should disappear as a folder: its contents are key bindings (to
`keys/bindings`), generator page descriptions (to `pages/generators`), and assorted choice lists (each to the
feature that uses it). `ui` currently holds both the lowest layer (text, style) and the highest (the app), which is
why it imports everything; splitting it into `text/` and `app/` removes most of section D's first row. Top-level
loose files (`named_edits.rs`, `track_instrument.rs`, `uses.rs`, `new_set.rs`, `history.rs`, `settings.rs`,
`preferences.rs`, `version.rs`) belong in `document/` or `app/`.

---

## Where the code contradicts the designs, and where the designs are weak

**Code versus `.claude/planning/DESIGNS.md` OTH-29.11–22 and `.claude/notes/ui/WIDGET_MODEL.md`:**

- Widget trait: the note specifies measure/arrange with an area and a canvas, and `press(&mut self)` on a widget
  that keeps state. The code's trait is width-in, lines-out, and is never used polymorphically.
- "Keys read the map, never a Cell written while drawing" (rule 7, DR6): violated in `field_page.rs`,
  `scene_view.rs`, `arrange_page`, `pattern_editor`, `kit/name_list.rs` (B3).
- "The tab box answers its own arrows" (OTH-29.19): `TabBox` is plain data with public members; the page moves the
  cursor inside it (`field_page.rs:704-902`). `Tab.on` and `Tab.not_ready` are generator-specific members in a
  generic widget.
- "A picker answers a value, never a position" (29.15): B5.
- "A key gives one of a value, a question or a refusal" (29.14): B6.
- "No class repeats the everywhere keys or lists its keys twice" (29.17): C5.
- "Layers run one way; no page uses a sibling" (29.18): D.
- "A field is a setting of an owner" (29.12): true for ClipPage only; `Owner` has 3 of 7 owners; `presented/` covers
  clip only.
- "A page holds no function deciding what a key does to a field" (DR11): ClipPage still has an offers table of
  seven entries and free functions for its pattern list (`clip_page.rs:147-183`).
- "Field dialog" widget (WIDGET_MODEL §7.5): not built; `NewPatternDialog` and `ImportDialog` draw fields by hand.

**Weak points in the design itself:**

1. It specifies what a page declares but not that the widget tree persists between keys. Without that sentence, an
   implementation can satisfy every bullet and still rebuild and index (which is what kit does). This is the most
   important addition.
2. `Owner` as a closed enum forces re-matching in every page function; a trait with typed handles does not.
3. `Presentation` as a record of function pointers recreates the "table instead of a type" pattern the redesign is
   meant to remove.
4. Allowing a hand-made tab (`Tab::Made`) beside declared tabs, with no end date, means two systems permanently.
5. "Converted page by page after a pilot" on top of `nodes::Field` means each conversion keeps the foundation;
   converting the foundation first (controls as stateful widgets, containers that own their cursor) and then the
   pages would make each page conversion smaller and final.
6. The design keeps `Identity` and three framework traits; it should say there is one page trait and that list,
   settings and row-editor pages are compositions of widgets, not three trait families with hooks.

**Suggested order of work:** (1) merge `Identity` into `Page` and unify the five offer types (mechanical, no
behavior change); (2) value-typed pickers and answers (B5); (3) make controls and the tab box real stateful widgets
and have the settings page hold a tree (B1–B3, B6); (4) convert pages onto it, deleting `Field`, `Kind`, `Drawn`,
`Edit`, `Change`, `Handlers`; (5) generator views as a trait; (6) directory moves last, when imports already point
the right way.

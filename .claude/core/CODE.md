# The code

The check counts what can be counted and says so when it fails: nesting, parameters, named values, unused items, import groups, privacy of settings, type names (unique, `Ui` first under `src/ux`), error types, `get_` names, macros, `unsafe`, and the crates each crate uses. The rules below are those it cannot count.

## Reuse and replacement

**MUST**
- Before writing a function, type or helper, Claude MUST search the whole workspace, tests and tools included, and reuse code that does the same work, moving it where every caller reaches it; a second version needs the user's choice.
- New code that replaces old code MUST delete it in the same change (its types, tables, readers and tests); old code a reader still needs is a numbered gap, and the work is unfinished until it goes.
- A function a change edits MUST meet every code rule whole after the change.
- When you change how the program works, update the docs to match. When you move or rename something, update everything that refers to it. Bug fixes don't need a docs change unless the docs are now wrong.

## Shape and names

**MUST**
- A size or nesting limit MUST be met by extracting a part that has its own responsibility and a name for it.
- A question the code asks, and a computation a condition depends on, MUST be a function named for what it asks.
- Values that travel together MUST be one type, a yes or no a two-value enum or a named field, and a closed set an enum with one table of each value's file key and label.
- A constructor MUST be `new`, or `from_` and its source, followed by at most two modifiers.
- A name MUST be the ordinary word a Rust programmer would search for (error, index, default, label), one word for each idea and one idea for each word, never taken from these rules or the user's words.
- A name MUST say what its thing is or does when read literally by a programmer who has not seen the code; a name that needs its comment to be understood, or that is a figure of speech, MUST be replaced.
- A function that acts MUST be named a verb and its object; a getter a bare noun; a yes or no `is_`, `has_` or `can_`; a conversion `to_`, `into_` or `as_`.
- A file MUST have one responsibility.
- Each file MUST start with a short comment that says what the file does.
- All other code has no comment by default. Claude MAY add a comment only to explain what is hard to see from the code: why it is done this way, how it works with other code, what a number means, or where a formula comes from.
- Claude MUST delete any other comment that it finds in code that it changes.
- A comment MUST describe only the file, type or function it is in, never the others of its kind: a kind's list is its registry.
- Every text the program shows MUST be a named constant, in its registered component's own folder or else in `src/strings/src/text/`, and a list of several components' texts MUST be built by walking their registry.
- Lengths and times MUST be rationals.
- A value MUST be stored, passed and compared as its number (a setting's percentage as a whole number from 0 to 100, while modulation and smoothing move the value the sound uses smoothly between whole numbers, never snapped to them), never as the text it is shown as ("30%"); only the program's one formatter for its kind turns it into text, and the check refuses a string literal that is a number, with or without a unit.
- A tool or analysis that reads Rust's structure MUST parse it with syn or the cross-reference index (`development/checks/src/scip.rs`); grep, sed and wc MAY do plain searches.
- A tool that enforces Rust style MUST be Rust under `development/`.
- A timing path (synthesis, the audio callback, the sender, the player's tick, the per-note export loop) MAY break a code rule for measured time.

**MUST NOT**
- The audio callback MUST NOT allocate or hold a lock for long in llamatron's own code; a hosted plugin's code MAY do either, since llamatron does not control it. A plugin that no track or undo step refers to MUST be unloaded and its memory freed.
- Claude MUST NOT add a crate for a front end without the user's yes.

## Objects and settings

**MUST**
- Every thing the program stores MUST be an object with private state, changed only through its own methods, which reject a bad value with an error and supply its defaults, so that no caller checks or fills them.
- Each setting MUST be declared once beside its object (key, label, kind, limits, default, error text) and reached only through that declaration (`scene.get(&REPEAT)`).
- An object MUST list its settings once, as tabs of column groups of columns of rows; reading, writing, checking and rows derive from that list.
- A component MUST live whole in its own folder, registered by one line in its kind's registry.
- Every panel, list and dialog that edits something MUST be described by an object.
- Loading and saving MUST go through `to_data` and `from_data`.
- Code MUST reach an object by name or by the row a cursor is on.

**MUST NOT**
- A description MUST NOT contain what only one front end has.

## The layers

**MUST**
- The model MUST declare what exists, how it is grouped, in what order and which action each thing is, every bar with its groups included.
- The session MUST turn each input into a change of the model by rules that follow from what the cursor is on (a field, a list row, a button, a grid cell), the same for every one of a kind.
- The view MUST draw each kind of thing one way, and work out the places a cursor can stand on, the session storing which one it stands on.
- Behavior in the window that belongs to the model or the session MUST be reported as a numbered gap.

## Set files

**MUST**
- Every setting MUST have a default, so that older files load, and is written only when it differs from it.
- A saved value MUST be its number with no unit ("100", never "100 Hz"; "4", never "4 bars"), its unit belonging to its setting's declaration; a file exported in a format this project does not control is written as that format requires.
- A structural change MUST move every shipped and test set in the same change, exports unchanged.
- A text setting that can be turned off MUST write off as `false`, and an unset setting MUST be left out, or written `null` where a list needs a place.

## TypeScript (the window's page)

Its type check and its lint both test for strict types, unused names and switches that miss a case.

**MUST**
- Every name or number used as a value MUST be a named constant.
- A name that is a Rust type's case MUST come from the generated types.
- Names MUST follow the Rust rules where they translate.
- The page MUST only place and draw descriptions and send inputs on, every text a person sees arriving in the description.

**MUST NOT**
- Code MUST NOT use `any`, or a `!` asserting a value is not null without a comment giving the reason.

## Crates

**MUST**
- A crate MUST contain only what its line below states.
- A change to what a crate is for, or to which crates it uses, and a change that adds or removes a crate, MUST change that crate's line and the table in `development/checks/src/crate_lines.rs` in one commit, made with the commit script, after the user's yes to the line's wording.

**Crates** (one line a crate, in the form the check reads; *today* marks where a crate still breaks its line, until the named step of `../llamatron_designs/WINDOW_ARCHITECTURE.md`).
- `math`: numbers, rationals and the random source. Uses nothing.
- `strings`: every text the program shows, and the filling of placeholders. Uses `math`. Never logic.
- `midi`: MIDI's bytes and constants. Uses nothing.
- `music_theory`: intervals, chord shapes and scales. Uses `math`. Never a set or a pattern.
- `core`: the set file's data, and the types declarations are written with. Uses `math`, `strings`. Never a key, a width, a color or one object.
- `synthesis`: every built-in sound part and a plugin's place in a sound, their settings and layout declared. Uses `core`, `math`, `midi`, `music_theory`, `strings`. Never a page or a command.
- `model`: everything that exists and every operation on it: the set's objects, their settings and layouts, the pages, lists, bars, commands, prompts and addresses. Uses `core`, `synthesis`, `music_theory`, `midi`, `math`, `strings`. Never UI state, a key, playback, a size or a position on the glass.
- `engine`: realizes a song into timed notes, and answers what follows from a realized song. Uses `model` and the crates below it. Never UI state, a file format or sound.
- `importers`, `exporters`: files in and files out; `exporters` contains the one table of export kinds and alone the WAV file's format. Use `engine`, `model` and the crates below them; `exporters` also `playback` and `document`, for the sound the WAV file contains. Never UI state.
- `audio_thread`: gives a thread that works out sound the system's priority for sound. Uses nothing.
- `plugin_host`: hosts one VST3 plugin in a process of its own, the program `llamatron-plugin-host`: opens its bundle, plays it a span at a time from memory shared with the backend, saves and restores its state, opens its own window; and finds the plugins installed. Uses `midi`, `audio_thread`. Never the set, UI state or the glass.
- `backend`: makes sound, on the sound card and offline. Uses `synthesis`, `plugin_host` and the crates below them. Never UI state.
- `drawing`: describes once, for every front end, each picture on a page that is not a field, list, table or button (the piano roll, the pattern grid, the gauges, the one-row editors, the keyboards): its text in character cells, what each run of that text is, and the lines drawn over it. Uses `model`, `synthesis`, `music_theory`, `core`, `math`, `strings`. Never a key, an edit, or which page owns a cursor.
- `document`: the open set, its file, its undo history and the random source its edits draw from, every change passing through it; and the program's global settings and the computer's MIDI devices, each with their file. Uses `model`, `core`, `math`, `strings`. Never UI state or playback.
- `playback`: turns the open set into sound: the transport, the player, the preview, the offline renderer. Uses `document` (read only), `engine`, `backend`, `model` and below. Never UI state or a change of the set.
- `session`: one person's use of the program: their place (pages, cursors, focus), the open dialog, the drag, the clipboard, the status message, the start options; and their input: the key table, the dispatcher, a command's result applied once. Uses `document`, `playback`, `exporters`, `importers`, `model`, `core`, `strings`, `math`. Never what a command is, its text or whether it can be used; an edit's logic; drawing or describing; the text a value shows; the writing of the set's file; the backend or the engine; a function that only passes a call on; a type that only carries another crate's data in another shape. *Today* it contains pattern editing until C4.
- `ux`: describes and places for the page what the session and the model say. Uses `session`, `drawing`, `model`, `core`, `strings`, `math`. Never what an input means, a change of the set, or a type that only carries the model's or the session's data in another shape. *Today* it also uses `engine` (a gap until N6), and `document`, `playback` and `exporters`, read only, until N8 routes them through the session; it carries out the commands' actions that read where the cursor stands or a dialog it stores until C4 and C5, and the pattern page's commands' actions until their C2.
- `ux_tauri`: the window program. Uses `ux`. Never behavior.
- `tests_sound`: the tests that go through every built-in engine, effect and setting, each played alone by the backend, and what every test of a sound shares. Uses `backend` and the crates below it. Never a set, a song or a page. Never built into llamatron.
- `tests_sets`: tests that open sets, play songs or use several crates, but for those of `tests_sound`. `development/helper`, `development/checks`, `development/analysis`: development tools.
- `test_plugins`: a test synth and a test effect as VST3 plugins, which the tests load in place of a plugin installed on the computer. Uses nothing. Never built into llamatron.

# Developer Guide

How llamatron's code is put together, and how to change it: building and
running it, where each part lives, and the usual changes, a page and a field
above all. [Testing](TESTING.md) says how the checks work, and
[Architecture](ARCHITECTURE.md) is the tour of the parts for readers
who won't edit them.

## Overview

llamatron is a Rust program, one Cargo workspace in `src/`, a crate a layer.
Each crate uses only the crates below it, and the compiler holds it to that,
since a crate can reach only what its manifest names:

- `math`: exact numbers for lengths and times, and the random sources.
- `strings`: every word the program shows, in `src/strings/src/text/`.
- `model`: the set as its file holds it: values, objects, the schema that
  says what a file may hold, and reading and writing the file.
- `engine`: a song played into clips, with its generators and timing.
- `exporters` and `importers`: MIDI files and Live sets out, MIDI files in.
- `backend`: the sound and the timing of real-time playback: the built-in
  synths, FluidSynth and the MIDI sender, on threads of their own.
- `session`: what every front end shares: the document a person edits, with
  its undo history, real-time playback's transport and player, the pattern
  preview, the exports, and the music worked out from the set for a page.
- `tracker`: the text UI, its pages, dialogs and keys, over the session.
- `helper`: the development tool `llamatron-helper`, a subcommand for each
  check, comparison, generated file and measurement of the work; it holds
  llamatron to the program it replaced, walks llamatron's pages, takes the
  screenshots and writes the key map. Run with no arguments, it lists its
  subcommands.

A song travels up the layers: the model reads the file into objects, the
engine plays a song into a grid of clips, and the exporters write the grid,
or the tracker's player sends it as it plays.

## Building and Running

```
make                                          # the everyday tasks, each with what it does
sh setup.sh                                   # once: make, the tools' environment, then the build
make build                                    # build llamatron and its window after a change or a git pull
./new_llamatron.sh [SET]                      # the window on a set, or a new set
make run SET=examples/learning/08_tie.yml     # the tracker on a set
./llamatron.sh SET --to midi                  # export without the tracker
make -f Makefile.dev test                                     # every crate's tests
make -f Makefile.dev check                                    # everything a change can affect, before a commit
make docs                                     # the screenshots and the website
```

`make build` (or `sh build.sh`) builds the release program,
`src/target/release/llamatron`, and the window, `src/target/release/llamatron-window`,
fully optimized: the quality version a person plays. It rebuilds only what changed
since the last build. For quick work, `cargo build` and `cargo test` in `src/` work
as in any Rust project.

## Where Things Live

| To change | Look in |
| --- | --- |
| What a set file may hold, a setting's range or default | `src/model/src/schema/` |
| How a set is read, written or migrated from an older layout | `src/model/src/file/` |
| The objects: the set, songs, tracks, scenes, clips, patterns | `src/model/src/objects/` |
| How a song plays into notes | `src/engine/src/realizer/`, `src/engine/src/clip_player.rs`, `src/engine/src/pattern_player/` |
| A generator | `src/engine/src/generators/` |
| An export | `src/exporters/src/` |
| A page or a dialog | `src/tracker/src/pages/`, in folders by what the page edits |
| A key | `src/tracker/src/keys/bindings/` |
| A word the program shows | `src/strings/src/text/` |
| Real-time playback | `src/session/src/playback/realtime/` and `src/backend/` |

## How a Page Works

Every screen is a page: a type that implements the `Page` trait
(`src/tracker/src/page_core/page.rs`). The tracker keeps a stack of pages, the main
screen at the bottom and never closed (`src/tracker/src/main/page_stack.rs`);
`app.show_page(...)` opens one over the rest and
`app.go_back()` closes it. Each time a key is pressed the tracker asks the top
page which keys it offers where its cursor is, finds the key among them and
hands it to the page, and then draws the page again. A page never draws
straight to the terminal: it hands back lines of styled text, and the tracker
lays them out under a header and over a legend of the keys it offered.

So a page answers a few questions:

- its name and its crumbs, the path shown at the top left;
- the keys it offers now, which are both what it handles and what its legend
  shows;
- what a key does;
- its lines, for a width and a height;
- what kind of place its cursor is on, such as a clip on Arrange, which lets
  the walk of the program, the key map and the tests tell one place from
  another.

A page changes the set only through the document, `app.document`, so that
every change is checked by the schema and becomes one step of undo.

## Adding a Settings Page

Most pages that edit a thing are settings pages: a name, a column of
settings or tabs of them, and buttons. `FieldPage`
(`src/tracker/src/fields/field_page/mod.rs`) draws every one of them, moves the
cursor, and handles the keys every field shares: stepping, typing, picking
and clearing.

A page whose fields are settings of one thing in the set is written as a
layout. The thing is its target (`src/tracker/src/fields/settings_target.rs`):
the set, a scale, the current song, a track, a scene, a clip or a generator. A
target only says which thing is meant; its settings stay in the set, where the
target reads and writes them one way, and knows what the schema says of each. The Scene page is a
small example to read first
(`src/tracker/src/pages/arrange/scene_page/mod.rs`). Such a page needs:

1. A type holding which target the page edits, such as a scene's place, which
   implements `HasKeyClass` and `Identity` (its name, its key class, its crumbs and
   its theme) and `SettingsPage`
   (`src/tracker/src/fields/declared_page.rs`): its target and its layout.
2. Its layout (`src/tracker/src/fields/layout.rs`): its name, its settings
   one under another or in tabs of columns, each named by its setting alone,
   and its buttons. The settings framework makes each setting's field from
   the schema: a true-or-false setting is a toggle, a whole number is stepped
   and typed within its range, a choice is stepped and picked among its
   choices, and a text is typed.
3. An entry in the target's table of setting specs
   (`src/tracker/src/fields/setting_specs/`) for each setting whose field says
   more than the schema does: its label, the names of its choices, where its
   value comes from where the target has none, what `Bksp` gives back, the
   names it is picked among, or a field of its own where it is none of the
   schema's kinds.
4. Its keys, as a class of its own in `src/tracker/src/keys/bindings/`
   that takes the settings page's shared bindings and adds its own.
5. Its words, as constants in `src/strings/src/text/`.
6. A way in: the page or key that opens it calls
   `app.show_page(Box::new(FieldPage::new(...)))`.

A page of controls that are no settings of one target, such as the Draws page
(`src/tracker/src/pages/set/draws_page/mod.rs`), implements `FieldPageContent` instead and
returns its fields itself, each made by one of `Field`'s constructors in
`src/tracker/src/fields/field/mod.rs` with what its edits do declared on it
(`on_change`, `on_press`, `on_clear`, `on_open`).

## Adding a Field

A setting added to a page written as a layout is three small changes:

1. The setting in the schema, with its range and default.
   `src/model/src/schema/` holds every setting, and the setting's one check
   is what both reading a file and the field's edits ask.
2. The setting's name in the page's layout, in the column it belongs to.
3. Its entry in the target's table of setting specs, with its label, a
   constant in `src/strings/src/text/labels.rs`, and whatever else its field
   says beyond the schema.

The label width, the cursor, the legend, `[` and `]`, ENTER, `Bksp`, storing
and undo then all work as on every other field.

## Adding a Kind of Control

Every row of a settings page is a control: a toggle, a number, a choice, a
line of text, a name, a button, a section's heading, a row of cells, a table's
row. Each is a type in a file of its own in
`src/tracker/src/fields/controls/`, under the `FieldControl` trait of that
folder's `mod.rs`. A control says how its row is drawn, which keys it offers
while the cursor is on it, what each key makes of it, and what an edit of it
writes. What a control leaves unsaid is a plain setting's: its label and value
on one line, ENTER and `Bksp` as its row says them.

A new kind of row is a new file there implementing the trait, and a
constructor on `Field` that makes a field holding it. A row only one page
shows, such as the Draws page's strip of slots, is given to a field with
`drawn_as`. Nothing else changes: the settings page, the tab box and the
legend ask the control and never test which kind a row is.

## Keys and Words

Every key binding is in one table, `src/tracker/src/keys/bindings/`:
a module for each page, dialog and component, each binding the keys that press
it, the name the legend shows and what it does, and lists saying which
bindings the legend and the help show. The table keeps a file for each area of
pages (Arrange, the pattern editor, the set's pages, the generators, the
dialogs), and its `mod.rs` holds the keys every page shares and those of the
widgets, such as a list's cursor and the tab box's tabs. A page offers only its
own class's bindings. A page lists each of its own keys in a key table
(`src/tracker/src/page_core/key_table.rs`): each entry holds the key's
binding, when the key is available and what it does, so that the keys the
legend shows and the keys the page answers are always the same; a list page,
a one-row editor and a settings page each give the entries of their own keys
besides the ones their rows and fields share. After changing a key, `make -f Makefile.dev keymap` writes
`.claude/reference/KEYMAP.md` again.

Every text the program shows is a constant in `src/strings/src/text/`, by how
it is used: `errors.rs` for what went wrong, `labels.rs` for names on screen,
`legends.rs` for keys, and `messages.rs` for the status line and dialogs. A text with blanks is filled by name with `named`, so
that `"no pattern called ({name})"` reads the same in the code and on screen.

## Rules of the Code

The code is meant to be read by people who maintain it without help:
readable over clever, a function short enough to read at a glance, names that
need few comments, no `unwrap` outside tests, and a named constant for every
number or text whose purpose isn't plain. The rules
in full, with how every page and dialog behaves, are in `CLAUDE.md`.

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

- `math`: exact numbers for lengths and times, and the random source.
- `strings`: every word the program shows, in `src/strings/src/text/`.
- `midi`: MIDI's bytes and constants.
- `music_theory`: intervals, chord shapes and scales.
- `core`: the set file's data, and the types settings are declared with.
- `synthesis`: every built-in sound part, with its settings declared.
- `model`: everything that exists and every operation on it: the set's
  objects, their settings and layouts, the pages, lists, bars, commands and
  dialogs.
- `engine`: a song played into clips, with its generators and timing.
- `exporters` and `importers`: MIDI files and WAV files out, MIDI files in.
- `backend`: the sound and the timing of real-time playback: the built-in
  synths, FluidSynth and the MIDI sender, on threads of their own.
- `drawing`: what no standard widget shows, drawn in character cells.
- `document`: the open set, its file and its undo history; every change
  passes through it.
- `playback`: the open set turned into sound: the transport, the player, the
  preview and the offline renderer.
- `session`: one person's use of the program: where they are, the open
  dialog, the clipboard, and the handling of their keys and clicks.
- `ux`: the descriptions of what the page shows, placed for it.
- `ux_tauri`: the application's program, which shows the page.
- `helper`: the development tool `llamatron-helper`, a subcommand for each
  check, comparison, generated file and measurement of the work, such as
  recording the application's tests and pictures. Run with no arguments, it
  lists its subcommands.
- `analysis`: the development tool `llamatron-analysis`, which measures songs
  and sounds: how loud a set's players are, and the
  presets of a synth compared with each other.
- `checks`: how the checks of the code's style read Rust, and the command line
  that both tools share.

A song travels up the layers: the model reads the file into objects, the
engine plays a song into a grid of clips, and the exporters write the grid,
or playback sends it as it plays.

## Building and Running

```
sh setup.sh                                   # once: installs what is missing, then builds
make build                                    # build llamatron after a change or a git pull
make run SET=examples/learning/08_tie.yml     # the application on a set
make build-site                               # the website
make                                          # list every command for playing llamatron
make -f Makefile.dev check-changes            # test what your changes can affect
make -f Makefile.dev check                    # the whole check, before a landing
make -f Makefile.dev                          # list every command, those of development too, in groups
```

`make build` builds the application, `src/target/release/llamatron`, fully
optimized, with the program that runs each plugin and `llamatron-helper`. It
compiles only what changed since the last build. After a landing
(`make -f Makefile.dev land`) the same place has a quicker build of the code
just landed, until the next `make build`. While you work,
`make -f Makefile.dev check-changes` finds out what you changed and tests what it
can affect. A plain `cargo build` or `cargo test` would compile everything a
second time.

Every job of building and developing is a target of `Makefile` or
`Makefile.dev`, so the two lists show all there is. A target's name says what
it does first: `build-` makes a file, `test-` runs tests, `check-` checks,
`compare-` compares, `install-` installs and `show-` prints.
A target can run a script, and lists the targets it needs built first. No
script runs a target but `setup.sh`. A new script or command that is started by
itself gets a target, with a line that says what it does.

## Where Things Live

| To change | Look in |
| --- | --- |
| What a set file may hold, a setting's range or default | `src/model/src/schema/` |
| How a set is read, written or migrated from an older layout | `src/model/src/file/` |
| The objects: the set, songs, tracks, scenes, clips, patterns | `src/model/src/objects/` |
| How a song plays into notes | `src/engine/src/realizer/`, `src/engine/src/clip_player.rs`, `src/engine/src/pattern_player/` |
| A generator | `src/engine/src/generators/` |
| An export | `src/exporters/src/` |
| A page, a list, a bar or a dialog | `src/model/src/pages/` and `src/model/src/commands/` |
| A command | `src/model/src/commands/command.rs` |
| A key | `src/session/src/commands/keys.rs` |
| How a region of the page is described | `src/ux/src/description/` |
| How the page draws a kind of thing | `src/ux/tauri/web/src/widgets/` |
| A word the program shows | `src/strings/src/text/` |
| Real-time playback | `src/playback/src/realtime/` and `src/backend/` |

## How a Page Works

The application is three layers over the set. The model declares what exists;
the session holds a person's place and turns each input into a change; the
view describes and draws what the session says.

- **The model** (`src/model/`) declares each object's settings once, beside
  the object, with its file key, label, kind, limits and default, such as a
  draw's in `src/model/src/objects/song/draw_settings.rs`. The object lists
  its settings as tabs of column groups of columns of rows, and reading,
  writing, checking and a page's rows all come from that list. The pages and
  what each shows are in `src/model/src/pages/`, and every command, the bars of
  buttons and the menus in `src/model/src/commands/`: what a command is called,
  its icon, when it can be used and what it does.
- **The session** (`src/session/`) holds where the person is: the open page,
  its tab and its cursor, the sidebar, which region has the keyboard, the open
  dialog, the clipboard and the status. Its key table
  (`src/session/src/commands/keys.rs`) gives each command its keys, and its
  dispatcher (`src/session/src/commands/dispatcher.rs`) finds the command a
  key gives where the cursor is and carries it out, as one step of undo. A key
  does the same thing on every field, list row, button or grid cell of a kind,
  so no page spells out its own keys.
- **The view** (`src/ux/`) describes each region for the page to draw (the top
  bar, the sidebar, the page, a dialog) in `src/ux/src/description/`, places
  them, finds what is under the pointer and sends every key and click to the
  session. The application's program (`src/ux/tauri/`) shows the page in the
  system's web engine. The page (`src/ux/tauri/web/`) draws each kind of thing
  one way and decides no behavior.

A change to the set goes through the open set (`src/document/`), so that every
change is checked and becomes one step of undo.

## Adding a Setting

A new setting is declared once beside its object, and added to the object's
list of settings where it should stand on the page. The page, the file, the
checks and the keys follow from the declaration, with nothing written for the
page. Its label and any word it shows are constants in
`src/strings/src/text/`, or in its component's own folder for a built-in
synth's part.

## Adding a Command

A command is declared in the model's table of commands
(`src/model/src/commands/command.rs`), with its text, its icon, when it is
shown or can be used, and its action: an operation on the model, a page to
open, a dialog or a request to the program. Its keys are one line of the
session's key table. The legend, the keys list (F1) and the menus read both
tables, so they always match what the keys do.

## Keys and Words

Every key is in the session's key table, and a key doing the same job on many
pages is written once. Every text the program shows is a constant in
`src/strings/src/text/`, by how it is used: `errors.rs` for what went wrong,
`labels.rs` for names on screen, `legends.rs` for keys, `window.rs` for the
application's captions, and `messages.rs` for the status and dialogs. A text
with blanks is filled by name with `named`, so that
`"no pattern called ({name})"` reads the same in the code and on screen.

## Rules of the Code

The code is meant to be read by people who maintain it without help:
readable over clever, a function short enough to read at a glance, names that
need few comments, no `unwrap` outside tests, and a named constant for every
number or text whose purpose isn't plain. The rules
in full, with how every page and dialog behaves, are in `CLAUDE.md`.

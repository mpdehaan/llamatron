# How llamatron's code is written

The rules for the code, in any language it is written in: the Rust program in `src/`, and the small tools in
`internal_tools/` and `python/`. `.claude/rules/RUST.md` holds the Rust's own rules besides these, clippy and rustfmt among
them, and `developer_docs/ARCHITECTURE.md` explains the design they serve. The code MUST be easy for people to maintain without AI:
plain code, comments that explain why, tests that read clearly. Every internal tool, script and test, in any
language, is held to exactly the same standard as the program itself: no rule here, nor in `.claude/rules/RUST.md` or
`.claude/rules/TESTING.md`, is relaxed for them, and the checks read them as they read the program.

## Readability

- **The rules come before the code nearby.** Before changing code, Claude reads every rule for it: this file,
  `.claude/rules/RUST.md` for Rust, `.claude/rules/TESTING.md` for a test, `.claude/rules/UX.md` for a page,
  `.claude/rules/SYNTHS.md` for a sound. A line modeled on nearby code is checked against them before it is written.
  Nearby code that breaks a rule shows how the program works, never how to write: the new line follows the rule, and
  the old one is fixed where its function is touched or named in the recap.
- **The entire function touched is brought up to standard.** A function is touched when any line of its body or
  signature changes, and then the entire function, never only its changed lines, meets every rule here: four
  arguments or one named struct, no bare yes or no, no value typed in place, three blocks deep at most, one level top
  to bottom, its texts constants, documented. Where it is too large, it is brought up first in a commit of its own
  with every export unchanged, and the change follows; where that would change an export or cost time on a timing
  path, it is left and named in the recap.
- **Bounds for stepping**: moving through a list goes through the one stepping helper, which handles an empty list. A
  direction is a value, such as up or left, never a key's name compared as text.
- **Readable over clever.** Explicit, simple, flat; errors never pass silently.
- **Flat over nested.** Three blocks deep at most. An early end returns early, with `let ... else` or a guard. A loop
  body that would need a fourth level is a function named for one turn of the loop. A closure holds one expression.
- **Plain over clever.** Always written the plain way, never: a closure called where it is written; a tuple matched to
  test two things at once; a chain of more than three adapters, or a closure inside a closure; a thing recognized by
  the spelling of its name; a tuple standing for parameters.
- **A table's order is written once**: the order of a table's entries, such as its columns or its rows, is the table's
  own, and every list drawn from it follows it rather than repeating it.
- **Timing comes first where it matters.** Only the functions of the five timing paths themselves, the synthesis, the
  audio callback, the sender, the player's tick and the render's per-note loop, MAY break a rule here where the rule
  would cost time, never the rest of the file around them. Each rule broken says, in a comment, what the plain way cost
  when it was measured, never that it will be measured; an allowance with no measurement is taken away when its
  function is next touched. Names, constants and documentation are never traded for time.
- **Every value with a meaning is named, in the entire program, tests included.** A number other than 0 and 1 in
  their plain sense, and every name used as a value (a file key or value, a setting, a kind, a mode, a note name,
  a chord symbol, a key name, an exporter tag, a sound's setting, a Mod Matrix source or destination, a key the
  tracker sends the backend), is a named constant or a named `let`, such as `let shown_rows = 7;`,
  `const PREVIEW_CHANNEL: i64 = 15;`, `asheville(OSC2_PITCH, amount)`. A list or table of names is built from the
  constants, never retyped. The empty text needs no name. A number defined in exactly one place, as a field of a
  description's struct, such as a setting's `highest` or its `default`, is named by its field. Held by `check-named-values` and
  `internal_tools/check_named_values.py`; an exemption needs the user's yes.
- **A rule about shape is met by naming the thing a person would name**, never by cutting code into pieces or a clever line.
- **Everything the program offers is registered.** Every component (engine, oscillator, filter, envelope, Amp,
  effect, LFO, Mod Matrix source and destination) and every page is an entry in its kind's registry, the one place the
  program builds it from and draws its lists from: no list of components or pages is written anywhere else, and a
  name no registry holds builds nothing rather than falling through to another.
- **No part names another.** A part's type is named only in its own folder and in its kind's own files, which
  register it, and nowhere in the tracker but its tables of ready-made sounds: a part or a page asks a part what it
  does or offers, through its description or its kind, never whether it is a type by name; what two parts share
  lives in a place of its own both use. The one connection by design is the patch's own: a low-pass gate in a part's
  place unhooks the envelope that part had. Held by `src/backend/tests/no_part_names_another.rs`, tests aside.
- **Self-contained from the start.** All work, of any kind and in any part of the program, is laid out as
  self-contained components before its first line is written, never gathered up afterwards: everything one
  component is, its data, defaults, names, texts, layout and behavior, lives in its own folder or file, so that
  changing it changes that place alone and never sprawls across tables, registries and pages elsewhere; only what
  several components truly share lives outside them, and the one line registering a component is the only edit
  elsewhere. Where existing code is spread thin, new work does not copy that shape.
- **Organized at every scale.** A file holds one subject in a sensible order, split only into things a reader would
  name; a type is a nameable thing with a visible
  contract; each line says plainly what it does. Three or four near-repeats get a helper whose name says what the shape means.
- **A function reads like a book**: a reader follows it from its names, order and shape, without its comments:
  1. One thing a line: a chain is named first, `let band = choices.band();`, then used.
  2. One level per function, top to bottom.
  3. Values traveling together are a missing type, proposed to the user.
  4. Statements over expressions where a statement reads more plainly.
  5. Names read as English, without repeating the type's name.
  6. A helper MUST mean something: its name says a thing a reader would name and its body reads plainly.
- **Short and shallow.** Functions short enough to read at a glance, nesting shallow, few parameters.
- **A call names its values.** A function takes at most four arguments, `self` among them as clippy counts it; past
  that its values are one plain struct named for what they describe, written at the call with each field named, a
  value left at its default through `..Default::default()`. No new builder is written (`Field`'s stays). A yes or no
  is never passed bare: it is a named field, or a two-value enum named for its meaning (`Blank::Allowed`); a named
  `let` passed as one carries the parameter's own sense (`not_ready`, never `ready`). A tuple holds only an obvious
  pair, such as `(lowest, highest)`: it is never a parameter standing for two or more arguments, and a function returns
  a tuple only of an obvious pair, three values or more as a named struct. A parameter every caller gives the same
  value is removed. Until every function meets it,
  clippy's `too-many-arguments-threshold` in each crate's `clippy.toml` is lowered a step at a time, crate by crate.
- **Steps that must go together are one function.** Where two or more steps always run together and leaving one out would be a
  bug, such as storing a scene's new name and following it in the crumbs, they live in one function named for the whole act,
  and every caller uses it.
- **Comments give the reason**, for a maintainer: never whose choice it was or when. Comments do not excuse unclear code.

## Objects

- **Behavior lives with the data it is about**: everything about a pattern is on the pattern. The one exception is
  musicianship: what a musician does to a pattern, such as inverting, developing or voice leading it, lives apart from the
  pattern's storage and works through its methods.
- **A type is a thing a reader would name**: a player, a cursor, a run of passes. Before adding a function, name the thing it
  belongs to.
- **Changes go through one door.** Data is changed only through the methods that check it, with the setting's one check from
  the schema; musical values (a note, a chord, a scale, a time signature) never change once made; pages change the set only
  through the document.
- **Names say what a function does.** `get_x` and `set_x` hand back or store what is held; anything else works something out
  and is named for it. Yes or no: `is_x`, `has_x`, `can_x`, or a verb (`loops()`).
- **Type names** are as a person would name them and unique across the program.
- **One word for one thing:** `move_cursor` an arrow moves a cursor; `shift` carries what the cursor is on, `drop` puts it down;
  `advance` time moves on; `remove_step` and `insert_step`; `step_count` a count, `steps` the steps; `remarks` a settings
  page's lines under its settings (`notes` is only music, or the set's Notes); `toggle`; a refusal is text or nothing.
- **One conversion, one place.** Turning a stored value into a number, a yes or no, a name or a list is a method of
  its type, written once (`Data::as_i64`, `Data::is_true`, `Data::whole`, `Data::map_of`); a helper found in two files
  with one body moves to the type it is about in the same change.
- **Asking a value its kind is a design smell** where the kinds could share a trait and be asked to act.

## Text and keys

- **Every shown or raised text is a template constant** in `src/strings/src/texts/`, filled by name: `ERR_` for anything saying
  what went wrong, dialog titles too, in `errors.rs`; `MSG_`
  for all else, in the module of how it is used (labels, legends, messages, marks, names, the command line). Comments and
  documentation stay where they are. A synth or effect part provides its own texts, its labels and its shown name, as
  named template constants in its own folder of `src/backend/src/parts/`; every other text stays in the strings crate.
- **Where names live**: every name used as a value is defined once, in the names crate (`src/names`), at the bottom of
  the layers, and imported, never redeclared as a local constant; every crate, the strings and the backend
  included, reads it there; a synth or effect part's own keys and limits are defined once in its own folder of
  `src/backend/src/parts/`, so that working on a part changes that folder alone, and only names shared beyond one part
  live in the names crate. Unused constants are removed. No list of sections or settings is kept by hand where the
  schema holds it. Different meanings are different constants even where their values agree: a dozen minimums of 0
  are a dozen constants, each named for what it bounds.
- **Data is built as data and serialized**: no code or data format is typed in a string anywhere, in any language,
  tests included; every format llamatron writes (YAML, JSON, MIDI or any other) is written by its library or the
  module that serializes it, never by formatting its text by hand; code a test reads is a file beside the tests,
  read by name; a tool that writes code uses a template. The screenshots' SVG is the one exception, waived by the
  user: `src/tracker/src/svg.rs` fills the names crate's `svg` templates by name, and otherwise meets every rule here.
- **Look before saying it is missing**: before writing code that reads or writes a format, or that does what a library
  might, the workspace's own modules and the crates its manifests already name are checked first, and a claim that
  nothing fits says what was checked.
- **Arrays stay arrays.** List-like data is stored as real values (sixteen booleans, never `'x...x...'`), in files and in
  memory. Display strings are made where shown.
- **Keys.** Every binding is in one table, `src/tracker/src/tables/keybindings.rs`, a class for each page, dialog and component, each binding its keys, the name the
  legend shows and what it does; a page binds only its class's bindings. A key is written only as a constant of the names
  crate's `keys`. UX rules are in `.claude/rules/UX.md`.

## Performance

- **Lengths and times are exact**: rationals, never decimals, except inside the render's hot loop, where a length is a pair
  handled in one place.
- **Fewer operations**: build each note once, keep steps as per-row arrays, work out what can be without playing, skip passes
  that do nothing. Every such shortcut MUST have tests of both paths, and is proved with every export byte for byte the same.
- **Work out an answer once** and keep it until what it came from changes; a cache nothing can see going stale MUST NOT be
  added.
- **Every generator is efficient on its own**; what its settings alone decide is worked out once.
- **Binding is late**: a degree stays a degree until the clip knows its scale; a groove is chosen at render. Never work out again
  what has not changed.

## The set file

- Every setting has a default, so older files load and new settings need no migration.
- A key rename or structural change moves every shipped set and test set to the new layout in the same change, exports
  unchanged; when a migration is needed: `CLAUDE.md`, "Version".
- A tempo ramp changes the tempo at every step of the set's step size, a slope, never a stair of bars or beats (the
  user's rule); a visualizer setting is never refused, since modes come and go.
- A removed setting gets no migration: the reader passes over unknown names, and the next save drops them.
- A rename MUST update every reference by name.

## Files, scripts, documents

- No new folder whose name starts with a dot is committed, since one is easily missed in what a commit adds; `.claude/` is the
  one there is. Caches and other working files go in git-ignored dot folders, such as `.cache/`.
- Scripts are plain `sh`, `#!/bin/sh`, named with underscores. A script that installs
  something offers to install what it needs first and installs nothing without a yes.
- Every change carries its documentation and moves every path naming what it moved (`.claude/rules/DOCS.md`).

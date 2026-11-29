# How llamatron's Rust is written

The rules for llamatron's Rust, all of `src/` (the user's). Claude writes and maintains it alone, so it is held to a
standard a person who does not know Rust can trust: it builds itself, explains itself and fails safely.

## The user's rules

- Building is documented for a person who does not know Rust in `docs/BUILDING_THE_BACKEND.md`, and automated by
  `setup.sh` and `build.sh`, which check the toolchain, offer to install what is missing (nothing without a yes) and
  build; a prebuilt program comes later (OTHER_IDEAS.md, GitHub Actions).
- How it works, its architecture and how to change it, is in a separate development guide, `docs/BACKEND.md`.
- Error handling is robust: no `unwrap` anywhere but tests; no `expect` but in tests, in start-up checks, and where a
  type's own methods keep the thing looked up always there (a set's current song, an open editor's pattern), each
  under `#[expect(clippy::expect_used, reason = ...)]` saying what keeps it true; errors carry context and
  reach people as messages from `src/strings/src/texts/`; a panic is caught at every edge of a thread of its own, the
  sender's, the renderer's and the audio callback's, and never unwinds across it.
- Every safety check of the backend's `src/backend/src/engine/safety.rs` is kept, whatever a patch does, and none can be turned off
  (`.claude/rules/SYNTHS.md`, "Protections whatever the patch").
- No zombie processes: whatever Rust starts, a thread or a process, ends when its owner ends, and every stream closed on the way
  out.
- The visualizers are ported from the retired Python's constants and intent, not screen for screen: the comparisons do not hold
  them, and their algorithms may be made better, remembering a person is watching.

## The code

- Every crate the UI uses (the tracker and its drawing) is approved by the user before it is added: Claude
  proposes it with what it does, who maintains it, how widely it is used and its license, and waits for the yes.

- `src/` is one Cargo workspace, a crate a layer (names, math, strings, model, engine, exporters, importers, backend, tracker), all
  building into `src/target/`; a crate uses only the crates its manifest names, so the compiler keeps the layering.
- The code is in folders by kind, as Rust arranges a crate (a folder a module, its `mod.rs` naming its parts and
  holding only what the kind shares): `protocol/`, `daemon/`, `audio/`, `engine/`, `instrument/`,
  `drums/`, `fluid/`, `sender/`, `dsp/`, `parts/`. Each component, such as one
  oscillator type, one filter, one envelope type or one effect, is a file of its own in its kind's folder; code that
  several kinds use lives in `dsp/`. A synth or effect part that has moved into `parts/`, grouped as `synth/` and
  `effects/`, is a folder of its own holding everything of it, its description, keys, limits and texts beside its
  sound, so that working on it changes that folder alone; the kinds move there one at a time. A folder holds one kind, and a file holds one component; where either grows a
  second, it is split in the same change. The tracker's module tree follows the same rule (the user's): a folder per
  area of pages, a file per page, and the widgets in their own folder.

- Lints: `[workspace.lints]` in `src/Cargo.toml`, each with its reason, and each crate's own `clippy.toml`; rustfmt
  at 100 columns; `use` lines in three blocks (`check-import-groups`); every warning denied. A lint that pushes toward
  chained combinators or changes a render's arithmetic MUST NOT be turned on, such as `map_unwrap_or`,
  `option_if_let_else` and the floating-point lints.
- The shape lints' limits only go down: each crate's `clippy.toml` sets its limits on a function's lines, its
  nesting and its arguments at the crate's worst function, or at the rule's own number where the crate is already
  inside it, and each is lowered as functions are brought up, never raised (`check-lint-limits`). An `#[expect]`'s
  reason states a fact about the code, never a promise of later work.
- Modules are `pub(crate)` unless another crate uses them, and no file holds a file-wide `allow(dead_code)`.
- Every name a file uses is imported by its own name, so that a reader sees where it comes from: no glob import
  outside a test module, whose `use super::*` is allowed; clippy's `wildcard_imports` holds it.
- No new name, comment or page refers to the retired Python or to "not ported"; existing ones are removed when their code
  is touched, and nothing not ported is reachable from a key, except the page that says a page is not ported yet, until
  the last is ported. A comment may say how the Python language writes or rounds a value the frozen answers hold.
  `check-retired-names` holds the names and comments.
- The code MAY do what only macOS offers where it helps, such as its audio threads' scheduling, and MUST do a
  generic thing elsewhere that is expected to work on any other system, such as Linux, which cannot be tested here:
  each such place says so and keeps both paths building.
- No `unsafe` outside the edges where the daemon calls the operating system (its clock, and the helper threads' real-time policy on a Mac) or the sampler library it loads at run time; each `unsafe` block has a comment saying why it is sound.
- The audio callback allocates nothing, takes no lock that another thread may hold for long, and reads
  its work from lock-free single-producer, single-consumer queues; patches are swapped whole. The sender thread and the
  player's tick take no lock another thread holds across expensive work: they use `try_lock` or a lock-free hand-off.
- A documentation comment says what a reader cannot get from the name and the signature. Every type, trait, module
  and function another module uses has one, and so does every function whose name alone leaves a question; a constant
  whose name and value say everything, such as a key's name, needs none. One comment stands on one item: a comment
  describing several constants is split, so that none drifts. A function needing a comment for one of its blocks
  names that block as a function. The documentation lints are turned on crate by crate as each crate meets the rule,
  the crates with the fewest gaps first; until then the rule is held by reading.
- An improvement to how a built-in filter sounds MAY be built without asking, reported in
  the recap with what changed and the timing before and after.
- Behavior is held, not samples: better synthesis is welcome wherever it suits the instrument,
  chosen and tested on purpose.

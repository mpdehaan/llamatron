# How llamatron is tested

The rules for running and writing tests. The Rust's own leaner rule is in `.claude/rules/RUST.md`; the agreed plan for what
is still to be built is in `.claude/planning/DESIGNS.md`, "The Rust testing strategy".

## Running

```
cargo test --manifest-path src/Cargo.toml --workspace             # every crate's tests, in the quick dev build
.venv/bin/python internal_tools/compare_llamatron.py STEP          # llamatron held to the retired Python's frozen answers
internal_tools/check_before_commit.sh                              # before committing code; check its real exit code
```

- The commit check runs rustfmt, clippy with every warning an error, the tests and a build of its own side by side, then
  the comparisons the changed crates can affect and the crash sweep, side by side, on that build. Its build, the
  commit-check profile, is as optimized as the release but quick to rebuild, every export held byte for byte as the
  release's are; `build.sh` always makes the full release, and the push tests it. Read its real exit code; never pipe it through `tail`. There is no git hook, and one MUST NOT be added.
- A commit is made only after the check's exit code has been read as 0, in a step of its own, never chained after the
  check in one command, through `internal_tools/commit.sh`, which refuses code the check has not passed as it stands;
  `.claude/settings.json` denies a plain `git commit`, `git add -A` and `git push`.
- `make push` runs every test and every comparison before any push, whatever changed.
- The comparisons (`internal_tools/compare_llamatron.py`) put every example and test set through each step, load, layout,
  migrate, save, edits, pattern edits, render, timeline, player, MIDI, Live and import, and the key tour's screens at 80x24 and
  160x50, and compare what llamatron makes with what the Python made of the same file before it retired
  (`py_legacy/frozen_test_data/`). A few `llamatron-compare` processes, one per core, answer set after set on their pipes; no set
  starts a program of its own. A set changed or made since the answers were frozen is held to llamatron's own answers,
  committed in `src/compare/answers/`; a set held to neither fails.
- The screens are to be held by page tests that read the page as a person does (How tests are written, below), never by
  whole-screen baselines; until those tests exist, the key tour's screens are compared with the retired
  program's frozen ones. The key tour keeps its crash sweep, every key on every page and no panic, and the key map's walk.
- The renders and exports (render, timeline, player, MIDI, Live and the other steps) are held to answers committed in git,
  which change only through `--record-approved-export-change`, run in the commit that makes the change the user asked for;
  never kept on one computer or rewritten by a plain run. What stands today is approved; a change the user asks for is made
  and recorded rather than held back by the old answers, and a difference no request explains is fixed or named in the
  recap. A set changed since the freeze gets llamatron's own committed answers in the same change.
- No commit of code, examples or tools goes in without the check passing. Documents and `.claude/` files are committed without
  a run, apart from code mid-change; a document naming paths runs `python/tests/test_doc_paths.py` first.
- Before and after a change that should leave the music alone, every export is compared byte for byte, the version line aside.

- A demo in `examples/`, in any folder, that does not open, play or export is a critical bug: it is
  raised with the user at once, ahead of the work in hand, and fixed before anything else, never carried as a note to
  a later recap. Every demo is opened and played by `src/tracker/tests/every_set_plays.rs`, and every demo's exports
  are held byte for byte by the comparisons.

## What a change must come with

- Tests hold what the program must keep doing for a person, never the history of how it got there: what a page
  does when a key is pressed, what a setting does to the sound, what a file becomes when exported. A one-off change,
  such as a rename, a moved setting, a new default or a migration of an older layout, is checked by a scratchpad
  test, written and run in `/tmp/claude/llamatron/` while the change is made and never committed; what lasts of it is
  held by a general test, such as every set in the test data opening and playing.
- A scratchpad test meets every rule a committed test does: its names and numbers are constants or named `let`s, it
  walks the registries and each layout's conditions instead of listing types, settings or values by hand, and it
  lives in `/tmp/claude/llamatron/`, copied beside the crate's tests only while it runs. A committed test is named for the
  behavior it holds, never for a change ("no longer", "is renamed", "now"). A bug's test holds the behavior the bug
  broke.
- Every behavior has a test, at the layer a person meets it: model rules, what a file refuses, what each page's keys do to the
  set, what the exporters write. Complex scenarios, not one happy path.
- Every setting a page can write is played by the render: a test writes each setting of every object's table and exports
  the set (`src/engine/tests/every_setting_plays.rs`).
- A feature no example uses deserves a discussion of how to feature it: in a learning example, where the examples stay
  progressive and no advanced or niche feature is hidden in an earlier one; in a demo it serves, rewritten only with the
  user's say-so; or, where it is too unusual for a person working through the examples, in test data. Until then its own
  tests hold it. A coverage report, run by the commit check, is to name every setting and pattern row no example uses, as
  a warning.
- A condition-specific shortcut MUST have tests of both paths.
- A bug fixed comes with the test that would have caught it.
- A built-in synth's control, engine or effect is tested as a person plays it: the sound the tracker writes, through
  `sound_spec`, compiled and played by the backend, in `src/tracker/tests/synth_controls.rs`, every setting moved
  changing the sound and an effect heard at full Mix. A backend test fed a spec written by hand never stands alone,
  since it cannot see a setting the tracker fails to send.
- A test that looks wrong MUST NOT be changed just to pass: work out what it protected, and ask the user where the choice is
  theirs.
- Test data MUST NOT live in `examples/`; a set made to test the program is a data file beside the tests.

## How tests are written

- Tests follow every rule of `.claude/rules/STYLE.md`: every setting, source, kind and number a test names is a constant
  or a named `let` (`let seed = 7;`), and limits come from the program's constants.
- **A UI test reads the page, as a Selenium test does**: it draws the screen as a person sees it and
  decides everything from what is drawn. It finds a field, a tab, a heading, a cell or a choice by its drawn label; moves the
  cursor with the arrows until the drawn `▶` or box is on it, never by a count of presses and never by setting a page's
  fields; presses keys through the tracker, as typed, so that the everywhere keys and dialogs act as for a person; and checks
  what the page then shows: the value beside a label, the legend's keys, the status line, a dialog's title and choices.
  One shared screen reader in the test support does the reading, and a test starts from a scenario helper there. The same
  holds for the screenshots.
- Keys are pressed by binding, never as letters; text the program shows is checked through its constant.
- **Layout is checked without baselines**: at every place the key tour reaches, at 80x24 and 160x50, no line overflows,
  every box joint meets its neighbors' arms, a focused layer has one cursor, a column's values start in line, a table's
  widths hold as its values step, and the legend and F1 fit 80x24; each low-level widget has unit tests of its widths,
  joints, scrolling and search.
- A test asserts on a named part (the set's data, the status line, a field's shown value), never on a whole screen.
- Keep the suite small: test a behavior once, at the layer a person meets it. Nothing the compiler guarantees is tested.
- Tests walk the registries (`.claude/rules/STYLE.md`) and never list components or pages by hand. A test fails for a
  file in a component folder that no registry names, and for a registered page the key tour cannot reach.
- A test of a crate's behavior uses its public contract, its types, functions and the document's methods; an inline unit
  test MAY reach its own module's private parts, and no further.
- A test starts from a named scenario, a set or a document made by a shared helper and named for what it holds, so that
  tests of the same thing start alike.
- A written file is checked by reading it back, never by matching its text. Random outcomes set a seed.
- Unit tests sit inline in the file they test; tests of a crate's behavior as a whole sit in the crate's `tests/` folder.

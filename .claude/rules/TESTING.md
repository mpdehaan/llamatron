# How llamatron Is Tested

How the checks work, and where a test goes: `developer_docs/TESTING.md`.

```
cargo test --manifest-path src/Cargo.toml --workspace             # every crate's tests, in the quick dev build
.venv/bin/python internal_tools/compare_llamatron.py STEP          # llamatron held to the retired Python's frozen answers
internal_tools/check_before_commit.sh                              # before committing code; read its real exit code
```

## Running and committing

| Id | Rule | |
| --- | --- | --- |
| T1 | The check | No commit of code, examples or tools without `internal_tools/check_before_commit.sh` passing: its real exit code read as 0, never piped through `tail`, in a step of its own, never chained with the commit. `internal_tools/commit.sh` refuses code the check has not passed as it stands; `.claude/settings.json` denies a plain `git commit`, `git add -A` and `git push`. |
| T2 | No hook | There is no git hook, and one MUST NOT be added. |
| T3 | Documents | Documents and `.claude/` files are committed without a run, apart from code mid-change; a document naming paths runs `python/tests/test_doc_paths.py` first. |
| T4 | Push | `make push` runs every test and every comparison first, whatever changed, on the full release. |
| T5 | Held answers | Every example and test set is held, step by step, to the retired program's frozen answers (`py_legacy/frozen_test_data/`), or, for a set changed or made since they were frozen, to llamatron's own answers in `src/development/compare/answers/`, committed in the same change. A set held to neither fails. |
| T6 | Changing an answer | The renders' and exports' answers change only through `--record-approved-export-change`, run in the commit that makes the change the user asked for; never kept on one computer or rewritten by a plain run. What stands is approved. A difference no request explains is fixed or named in the recap. |
| T7 | Music left alone | Before and after a change that should leave the music alone, every export is compared byte for byte, the version line aside. |
| T8 | Screens | Held by page tests that read the page (`T19`), never by whole-screen baselines. The key tour keeps its crash sweep (every key on every page, no panic) and the key map's walk. |
| T9 | A broken demo | A demo anywhere in `examples/` that does not open, play or export is a critical bug: raised with the user at once, ahead of the work in hand, and fixed before anything else, never carried to a later recap. Held by `src/tracker/tests/every_set_plays.rs` and the comparisons. |

## What a change comes with

| Id | Rule | |
| --- | --- | --- |
| T10 | What tests hold | What the program must keep doing for a person (what a page does when a key is pressed, what a setting does to the sound, what a file becomes when exported), at the layer a person meets it, in complex scenarios, not one happy path; never the history of how it got there. A committed test is named for the behavior, never for a change ("no longer", "is renamed", "now"). A bug fixed comes with the test that would have caught it, holding the behavior the bug broke. |
| T11 | One-off changes | A rename, a moved setting, a new default or a migration is checked by a scratchpad test in `/tmp/claude/llamatron/`, copied beside the crate's tests only while it runs, never committed, and meeting every rule a committed test does; what lasts of it is held by a general test. |
| T12 | Both paths | A condition-specific shortcut MUST have tests of both paths. |
| T13 | Every setting plays | Every setting a page can write is played by the render: `src/engine/tests/every_setting_plays.rs` writes each setting of every object's table and exports the set. |
| T14 | Synth controls | A built-in synth's control, engine or effect is tested as a person plays it: the sound the tracker writes, through `sound_spec`, compiled and played by the backend, in `src/tracker/tests/synth_controls.rs`, every setting moved changing the sound and an effect heard at full Mix. A backend test fed a spec written by hand never stands alone. |
| T15 | A feature no example uses | Deserves a discussion of how to feature it: in a learning example (kept progressive, nothing advanced hidden in an earlier one), in a demo it serves (`F4`), or, where too unusual, in test data. Its own tests hold it meanwhile. |
| T16 | A test that looks wrong | MUST NOT be changed just to pass: work out what it protected, and ask the user where the choice is theirs. |
| T17 | Test data | MUST NOT live in `examples/`; a set made to test the program is a data file beside the tests. |

## How tests are written

| Id | Rule | |
| --- | --- | --- |
| T18 | Style applies | Every rule of `STYLE.md`: each setting, source, kind and number a test names is a constant or a named `let` (`let seed = 7;`), and limits come from the program's constants. |
| T19 | A UI test reads the page | As a Selenium test does: it draws the screen as a person sees it and decides everything from what is drawn. It finds a field, a tab, a heading, a cell or a choice by its drawn label; moves the cursor with the arrows until the drawn `▶` or box is on it, never by a count of presses or by setting a page's fields; presses keys through the tracker, as typed, by binding, never as letters; and checks what the page then shows (the value beside a label, the legend's keys, the status line, a dialog's title and choices), text through its constant. One shared screen reader, `src/tracker/src/testing/screen_reader.rs`, does the reading; the screenshots do the same. A test that would draw the screen, look for a line or press a key in a loop of its own first gives the shared reader the missing question. |
| T20 | Named parts | A test asserts on a named part (the set's data, the status line, a field's shown value), never on a whole screen. |
| T21 | Layout without baselines | At every place the key tour reaches, at 80x24 and 160x50: no line overflows, every box joint meets its neighbors' arms, a focused layer has one cursor, a column's values start in line, a table's widths hold as its values step, and the legend and F1 fit 80x24. Each low-level widget has unit tests of its widths, joints, scrolling and search. |
| T22 | Registries walked | Tests walk the registries and each layout's conditions, never listing components, pages, settings or values by hand. A test fails for a file in a component folder that no registry names, and for a registered page the key tour cannot reach. |
| T23 | Scenarios | A test starts from a named scenario, a set or a document made by a shared helper and named for what it holds, so that tests of the same thing start alike. |
| T24 | Contract | A test of a crate's behavior uses its public contract and sits in the crate's `tests/` folder; an inline unit test MAY reach its own module's private parts, and no further. |
| T25 | Small suite | A behavior is tested once, at the layer a person meets it. A written file is checked by reading it back, never by matching its text. Random outcomes set a seed. |

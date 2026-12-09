# How llamatron Is Tested

How the checks work, and where a test goes: `development/developer_docs/TESTING.md`.

```
cargo test --manifest-path src/Cargo.toml --workspace             # every crate's tests, in the quick dev build
make -f Makefile.dev compare STEP=render                                # llamatron held to the retired Python's frozen answers
development/scripts/check_before_commit.sh                              # before committing code; read its real exit code
```

## Running and committing

| Id | Rule | |
| --- | --- | --- |
| T1 | The check | Claude MUST NOT commit code, examples or tools unless `development/scripts/check_before_commit.sh` has passed. Claude MUST read the check's real exit code as 0, and MUST NOT pipe the check through `tail`. Claude MUST run the check in a step of its own, and MUST NOT chain it with the commit. `development/scripts/commit.sh` refuses code that the check has not passed as it stands. `.claude/settings.json` denies a plain `git commit`, `git add -A` and `git push`. |
| T2 | No hook | The repository has no git hook. Claude MUST NOT add one. |
| T3 | Documents | Claude MAY commit documents and `.claude/` files without running the check, unless code is mid-change. Before committing a document that names paths, Claude MUST run `development/scripts/check_repository.sh`. |
| T4 | Push | `make -f Makefile.dev push` MUST run every test and every comparison first, whatever changed, on the full release. |
| T5 | Held answers | Every example and test set MUST be held, step by step, to the retired program's frozen answers (`development/py_legacy/frozen_test_data/`). A set changed or made since those answers were frozen MUST be held to llamatron's own answers in `development/comparisons/answers/`, and Claude MUST commit those answers in the same change. A set held to neither MUST fail the comparison. |
| T6 | Changing an answer | Claude MUST change the answers of the renders and exports only through `--record-approved-export-change`, run in the commit that makes the change the user asked for. An answer MUST NOT be kept on one computer only, and a plain run MUST NOT rewrite one. An answer that stands is approved. Claude MUST fix a difference that no request explains, or name it in the recap. |
| T7 | Music left alone | Before and after a change that should leave the music alone, Claude MUST compare every export byte for byte, the version line aside. |
| T8 | Screens | Page tests that read the page MUST hold the screens (`T19`). Claude MUST NOT add a whole-screen baseline. The key tour MUST keep its screens' test (every key on every page, no panic) and the key map's walk. |
| T9 | A broken demo | A demo anywhere in `examples/` that does not open, play or export is a critical bug. Claude MUST raise it with the user at once, ahead of the work in hand, and MUST fix it before anything else. Claude MUST NOT carry it to a later recap. Held by `src/tests/playing/every_set.rs` and the comparisons. |
| T27 | Tests while working | While working on a part, Claude MUST run only that part's tests, and MUST run the commit check once, before committing. The parts and their tests: the song wizard's writing, `cargo test -p llamatron-tests wizard::` and `cargo test -p llamatron-song-writing`; a generator, its crate's tests and `cargo test -p llamatron-tests playing::`; a page, `cargo test -p llamatron-tracker` with the page's name; a built-in synth, `cargo test -p llamatron-tests synths::`; the model or the file, `cargo test -p llamatron-model` and `cargo test -p llamatron-tests reading::`; a development tool, its own crate's tests. |
| T28 | The check's time | Claude MUST tell the user, in the next reply, whenever the commit check takes more than two minutes, with its slowest steps and their times, and MUST propose how to bring it back down. Claude MUST NOT run the whole check again only because a step that runs late failed; Claude MUST fix the step and run the check once. |

## What a change comes with

| Id | Rule | |
| --- | --- | --- |
| T10 | What tests hold | A test MUST hold what the program must keep doing for a person: what a page does when a key is pressed, what a setting does to the sound, what a file becomes when exported. A test MUST hold it at the layer where a person meets it, in complex scenarios and not in one happy path. A test MUST NOT hold the history of how the code got there. A committed test MUST be named for the behavior, and MUST NOT be named for a change ("no longer", "is renamed", "now"). A fixed bug MUST come with the test that would have caught it, and that test MUST hold the behavior the bug broke. |
| T11 | One-off changes | Claude MUST check a rename, a moved setting, a new default or a migration with a scratchpad test in `/tmp/claude/llamatron/`. Claude MAY copy that test beside the crate's tests only while it runs, and MUST NOT commit it. The scratchpad test MUST meet every rule a committed test meets. A general test MUST hold what lasts of it. |
| T12 | Both paths | A shortcut that applies only under a condition MUST have tests of both paths. |
| T13 | Every setting plays | The render MUST play every setting that a page can write. `src/tests/playing/every_setting.rs` holds this: it writes each setting of every object's table and exports the set. |
| T14 | Synth controls | Claude MUST test a built-in synth's control, engine or effect as a person plays it: the sound the tracker writes, through `sound_spec`, compiled and played by the backend, in `src/tests/synths/controls.rs`. The test MUST show that every setting, when moved, changes the sound, and that an effect is heard at full Mix. A backend test fed a spec written by hand MUST NOT stand alone. |
| T15 | A feature no example uses | Where no example uses a feature, Claude MUST discuss with the user how to feature it: in a learning example (the examples MUST stay progressive, with nothing advanced hidden in an earlier one), in a demo it serves (`F4`), or, where it is too unusual, in test data. The feature's own tests MUST hold it meanwhile. |
| T16 | A test that looks wrong | Claude MUST NOT change a test just to make it pass. Claude MUST work out what the test protected, and MUST ask the user where the choice is theirs. |
| T17 | Test data | Test data MUST NOT live in `examples/`. A set made to test the program MUST be a data file beside the tests. |
| T29 | A screenshot of every component | The screenshots are a check (`DC16`), so every component a page offers MUST have a screenshot of its settings: every type of oscillators, every filter, every Amp setting, every envelope type, every modulator, every effect, every built-in generator shown enabled on a track, with one for each mode of a generator whose modes change its settings, and the import and export pages. Each screenshot MUST stand on the component's own page of the documents and on its kind's index page. A new component MUST come with its screenshot in the same change. A test MUST walk the registries and fail for a component that has no screenshot. |

## How tests are written

| Id | Rule | |
| --- | --- | --- |
| T18 | Style applies | A test MUST meet every rule of `RUST.md`. Each setting, source, kind and number that a test names MUST be a constant or a named `let` (`let seed = 7;`). A test MUST take limits from the program's constants. |
| T19 | A UI test reads the page | A UI test MUST work as a Selenium test does: it draws the screen as a person sees it, and decides everything from what is drawn. The test MUST find a field, a tab, a heading, a cell or a choice by its drawn label. The test MUST move the cursor with the arrows until the drawn `▶` or box is on the target; it MUST NOT count presses and MUST NOT set a page's fields. The test MUST press keys through the tracker, as typed, by binding, and MUST NOT press them as letters. The test MUST check what the page then shows (the value beside a label, the legend's keys, the status line, a dialog's title and choices), and MUST name each text through its constant. The one shared screen reader, `src/tracker/src/testing/screen_reader.rs`, MUST do the reading; the screenshots use it too. A test that would draw the screen, look for a line or press a key in a loop of its own MUST first give the shared reader the missing question. |
| T20 | Named parts | A test MUST assert on a named part (the set's data, the status line, a field's shown value). A test MUST NOT assert on a whole screen. |
| T21 | Layout without baselines | At every place the key tour reaches, at 80x24 and at 160x50, the layout tests MUST show that no line overflows, that every box joint meets its neighbors' arms, that a focused layer has one cursor, that a column's values start in line, that a table's widths hold as its values step, and that the legend and F1 fit 80x24. Each low-level widget MUST have unit tests of its widths, joints, scrolling and search. |
| T22 | Registries walked | A test MUST walk the registries and each layout's conditions. A test MUST NOT list components, pages, settings or values by hand. A test MUST fail for a file in a component folder that no registry names, and for a registered page that the key tour cannot reach. |
| T23 | Scenarios | A test MUST start from a named scenario: a set or a document made by a shared helper and named for what it holds, so that tests of the same thing start alike. |
| T24 | Contract | A test of one crate's behavior alone MUST use the crate's public contract and MUST sit in the crate's `tests/` folder. A test that reads a set or uses several crates MUST sit in the `src/tests/` crate. An inline unit test MAY reach its own module's private parts, and MUST NOT reach further. |
| T25 | Small suite | A behavior MUST be tested once, at the layer where a person meets it. A test MUST check a written file by reading it back, and MUST NOT match the file's text. A test of a random outcome MUST set a seed. |
| T26 | Scenarios through the API | A shared helper that makes a scenario MUST build the set through the model's own operations (adding a song, its tracks, scenes, patterns, clips and generators, and setting their values), as the tracker's pages do, and MUST NOT assemble the set file's data itself. Only a test of the file's reading or writing MAY start from the file's data. |

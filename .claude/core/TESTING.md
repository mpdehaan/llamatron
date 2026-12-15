# Testing

What a test holds, which tests run when, and how a test is written. How each check works is described for people in
the testing guide, `development/developer_docs/TESTING.md`.

## What a test holds

A test holds what the program must keep doing for a person (a key on a page, a setting's sound, an export), at the layer where a person meets it, beyond the happy path, named for the behavior. The product is the window: no test is added to the text UI, which is drained and then deleted; a new test goes to the model, the session or the window. Every suite first checks, on every run, the main paths a person takes, done as a person does them; no filter or speed-up drops them. A page test presses keys and reads what the page shows. A test walks registries, never lists components by hand; a behavior every component of a kind keeps is one walk placed with the kind. A test of one component sits with that component. Never change a test just to make it pass: work out what it protected. Every example and test set is held to a recorded answer, byte for byte, changed only through `--record-approved-export-change` in the commit making the change the user asked for. Test data never lives in `examples/`. No test, capture or tool opens a window or shows in the Dock.

## Which tests run when (1576 A, 1577 A)

The tests run at four levels, each wider than the one before; a level runs only after the one before it passes.

| Level | When | What runs |
| --- | --- | --- |
| Unit tests | While a change is written, as often as it is tried | The tests of the module being changed: `cargo nextest run -p CRATE MODULE`, after the quick code checks of what changed |
| Functional tests | Before each commit on the work lane's branch | The quick code checks, formatting and clippy; the tests of every crate changed since the branch left `main` and of every crate that depends on one; the export comparisons of the crates changed |
| Integration tests | Once for each batch the work lane lands on `main`, of one item or many: `make -f Makefile.dev land`, the only way onto `main` | Every test of every crate, the page walk, every tour and main path, every export comparison; then the rebase, the fast-forward and the release build |
| Push tests | Only when the user asks for a push | The release build's tests and the website, as `make -f Makefile.dev push` holds them; the screens' test and the screenshots are set aside with the text UI until the window has its own tools (1678 A) |

- The functional tests are chosen by the workspace's own dependency graph (nextest's `rdeps()`), never by a list of
  crates kept by hand, so that a crate the change cannot reach is never tested and one it can reach always is. Window
  work runs the window's crates alone; a change to synthesis runs the synth tests and every crate that uses synthesis,
  the window's among them.
- The tests crate, `src/tests/`, which uses every crate, runs by its folders: one table, read by the functional tests'
  tool, names the crates each folder exercises (its synths and playing folders, for example, exercise synthesis and the
  engine), and a folder runs when one of its crates changed.
- A window change's functional tests run the window's tests and the main paths, and leave the page walk and the tours to
  the integration tests.
- Work on one page reruns that page's tests until it is right, then the window's functional tests before committing.
  A commit gathers the work of several such rounds, not one round each.
- A batch lands early when the user wants to try what it holds, or when a question blocks the rest of the work.
- A test failing at integration is fixed on the work lane's branch, and the integration tests run again whole.
- A slow test is profiled before it is changed, and its time measured before and after.

## Writing a test

- A test of a page reaches its place by what is under the cursor, never by counting key presses, so that it still works
  when a field is added above.
- A test of a page reads the page through the one shared reader (the window's `UiDescriptionReader`). A question the reader cannot answer yet is added to it rather than asked by hand.
- A test asserts on a named part (the set's data, the status line, a field's shown value), never a whole page. Page tests
  that read a page hold screens, with no whole-screen baseline.
- Name every value a test uses, such as `let seed = 7;`, and take limits from the program's own constants.
- Check a written file by reading it back, never by matching its text. A test of a random outcome sets a seed.
- A test starts from a test scenario. Its shared helper builds the set through the model's own operations, as pages do,
  never by assembling the file's data, which only a test of reading or writing a file *may* start from.
- A test of one crate's behavior alone uses the crate's public contract, in its `tests/` folder; a test that reads a set
  or uses several crates sits in the `src/tests/` crate. An inline unit test *may* reach its own module's private parts,
  nothing further.
- A shortcut applying only under a condition has tests of both paths.
- Check a rename, moved setting, new default or migration with a scratch test in the scratch folder, meeting every rule a
  committed test meets. It *may* be copied beside a crate's tests only while it runs; never committed. A general test
  holds what lasts of it.
- The render plays every setting a page can write; `src/tests/playing/every_setting.rs` holds this by writing each
  setting of every object's table and exporting the set.
- A built-in synth's control, engine or effect is tested as a person plays it: the sound the tracker writes, through
  `sound_spec`, compiled and played by the backend, in `src/tests/synths/`, the walks of every control in `controls.rs`
  and one component's tests in a file named for it, showing every setting, when moved, changes the sound, and an effect
  is heard at full Mix. A backend test fed a hand-written spec never stands alone.
- (Set aside with the text UI until the window has its own tools (1678 A).) The key tour keeps its test (every key on every page, no panic) and the key map's walk. At every place the key tour
  reaches, at 80x24 and 160x50, the layout tests show: no line overflows, every box joint meets its neighbors, the
  focused layer has one cursor, a column's values start in line, a table's widths hold as its values step, the legend
  and F1 fit 80x24. Each low-level widget has unit tests of its widths, joints, scrolling and search.
- (Set aside with the text UI until the window has its own tools (1678 A).) Every component a page offers has a screenshot of its settings (every type of oscillator, filter, Amp setting,
  envelope type, modulator and effect, every built-in generator enabled on a track, one for each mode whose settings
  differ, and the import and export pages), on the component's own documents page and its kind's index page, added in
  the same change as the component. A test walks the registries and fails for a component with no screenshot.

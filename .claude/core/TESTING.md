# Testing

What every test follows, the kinds of test and what each must cover, and which tests run when. How each check works is
described for people in the testing guide, `development/developer_docs/TESTING.md`.

## Every test

- A test holds something the program must keep doing for a person, at the layer where a person meets it, and is named
  for that behavior.
- A test covers the normal use and every way it can fail or be refused: each path is its own test. A shortcut that
  applies only under a condition has a test of each path.
- A behavior every component of a kind keeps is one test that walks the kind's registry, placed with the kind; a test
  never lists components by hand. A test of one component sits with that component.
- Every suite first checks, on every run, the main paths a person takes, done as a person does them; no filter or
  speed-up drops them.
- Never change a test just to make it pass: work out what it protected.
- Name every value a test uses, such as `let seed = 7;`, and take limits from the program's own constants. A test of a
  random outcome sets a seed.
- A test starts from a test scenario, built through the model's own operations as a person's edits are, never by
  assembling a file's data, which only a test of reading or writing a file *may* start from.
- Test data never lives in `examples/`. No test, capture or tool opens a window or shows in the Dock. New tests go to
  the model, the session or the window, never to the text UI in `legacy/`.
- Check a rename, moved setting, new default or migration with a scratch test in the scratch folder, meeting every rule
  a committed test meets; it *may* be copied beside a crate's tests only while it runs, never committed; a general test
  holds what lasts of it.

## The kinds of test

**Unit.** One function or type alone: a rule, a calculation, a parser. Lives in a `tests` module at the foot of its
file, or a `tests.rs` beside it, and *may* reach its own module's private parts, nothing further. Example: a scale's
notes; two rational lengths added.

**Model and session behavior.** What an object or an operation does: its settings, its edits, its refusals, its
prompts and its result. Lives in the model's or the session's crate; a test of one crate's behavior alone uses the
crate's public contract, in its `tests/` folder. Example: Delete on the song's last scene is refused with its reason;
Munge's Roll left moves every note one step.

**Window.** What a person does on a page and what the page then shows: keys pressed and clicks made through the one
shared reader (the window's `UiDescriptionReader`), which also reads what the page shows. A question the reader cannot
answer yet is added to the reader, never asked by hand. A test reaches its place by what is under the cursor, never by
counting key presses, and asserts on a named part (a field's shown value, a dialog's title), never a whole page. Lives
in the window's crate. Example: `]` on a field steps its value; Bksp on a used pattern opens a dialog listing its uses.

**End to end.** The real page in headless WebKit, through the test door: the main paths, the tours, the page walk and
the layout rules at every stop (text inside its lines, nothing cut, the cursor visible). Lives in the window program's
end-to-end tests. Example: every way a person opens, moves between and leaves the pages. Every component a page offers
has a screenshot of its settings, held by a test that walks the registries: set aside until the window has its own
screenshot tool (1678 A). A tour is for layout and looks only (3363, the user): each stop pictures something no other
stop shows and holds the layout rules there: each page kind and tab once, each state that changes the look (playing, a
dialog or picker open, a drag) once, each built-in component once, and other window or type sizes only on pages whose
layout changes with size. A tour never repeats a page kind in another set or instance, never changes a value and
changes it back, and never holds editing behavior (a field's keys, clicks and values), which the window tests and the
page walk hold, taking no pictures.

**Sound.** What a synth, an effect or a setting sounds like, measured. A built-in synth's control, engine or effect is
tested as a person plays it: the sound the session writes for it, through `sound_spec`, compiled and played by the
backend, in `src/tests/synths/`: the walks of every control in `controls.rs`, and one component's tests in a file named
for it, showing every setting, when moved, changes the sound, and an effect is heard at full Mix. A backend test fed a
hand-written spec never stands alone. The export plays every setting a page can write:
`src/tests/playing/every_setting.rs` writes each setting of every object's table and exports the set. Example: every
engine plays as loud as the piano.

**Files.** Reading and writing set files: what opens, what is refused and where, what reads back the same. A written
file is checked by reading it back, never by matching its text. Lives in `src/tests/reading/`. Example: a file with an
unknown setting is refused with its place.

**Export comparisons.** Every example and test set through each export step, held to a recorded answer byte for byte,
changed only through `--record-approved-export-change` in the commit making the change the user asked for. Run by the
helper's `compare-*` steps, not by `cargo test`. Example: every example's MIDI export unchanged.

## Which tests run when (1576 A, 1577 A)

The tests run at four levels, each wider than the one before; a level runs only after the one before it passes.

| Level | When | What runs |
| --- | --- | --- |
| Unit tests | While a change is written, as often as it is tried | The tests of the module being changed: `cargo nextest run -p CRATE MODULE`, after the quick code checks of what changed |
| Functional tests | Before each commit on the work lane's branch | The quick code checks, formatting and clippy; the tests of every crate changed since the branch left `main` and of every crate that depends on one; the export comparisons of the crates changed |
| Integration tests | Once for each batch a work lane lands on `main`, of one item or many: `make -f Makefile.dev land`, the only way onto `main`, one landing at a time under the landing lock | The rebase onto `main`; then every test of every crate, the page walk, every tour and main path, every export comparison; then the fast-forward, only if `main` has not moved since the rebase, and the release build |
| Push tests | Only when the user asks for a push | The release build's tests and the website, as `make -f Makefile.dev push` holds them; the screenshots are set aside until the window has its own tools (1678 A) |

- The functional tests are chosen by the workspace's own dependency graph (nextest's `rdeps()`), never by a list of
  crates kept by hand, so that a crate the change cannot reach is never tested and one it can reach always is.
- The tests crate, `src/tests/`, which uses every crate, runs by its folders: one table, read by the functional tests'
  tool, names the crates each folder exercises, and a folder runs when one of its crates changed.
- A window change's functional tests run the window's tests and the main paths, and leave the page walk and the tours to
  the integration tests.
- Work on one page reruns that page's tests until it is right, then the window's functional tests before committing. A
  commit gathers the work of several such rounds, not one round each.
- A batch lands early when the user wants to try what it holds, or when a question blocks the rest of the work.
- A test failing at integration is fixed on the work lane's branch, and the integration tests run again whole.
- A slow test is profiled before it is changed, and its time measured before and after.

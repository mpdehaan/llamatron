# Testing

How llamatron is checked: what to run, and how each check works. The
[Developer Guide](DEVELOPER_GUIDE.md) says how the code is put together.

## Running the Checks

```
make -f Makefile.dev check                                                     # everything a change can affect, before a commit
make -f Makefile.dev test                                                      # the Rust's own tests
make -f Makefile.dev compare STEP=render                                       # one comparison step
src/target/release/llamatron-helper check-screens SET          # a walk of the program on a set
```

`make -f Makefile.dev check` first runs the checks that take seconds, then rustfmt and
clippy, every test and a build of its own side by side, then the comparisons
of the exports the changed crates can affect, side by side on that build. Its
build is as optimized as the release but quick to rebuild; `make build` always
makes the full release, and `make -f Makefile.dev push` tests it. It prints each step's time,
slowest first, and its exit code says whether everything passed. `make -f Makefile.dev push`
runs every check, whatever changed, before any push, with the screens'
comparison, the screens' test, the screenshots and the architecture diagram.

## The Rust's Own Tests

A unit test sits with the one thing it tests: in a `tests` module at the
bottom of that component's file, or in a `tests.rs` beside it where the tests
are long. A page's tests sit beside the page, one file for the whole page and
one for each tab or part with tests of its own, such as `kit_tests.rs`. A file
for a kind (every effect, every filter) holds only tests that walk the kind's
registry; a test of one component sits in that component's folder. A test of
one crate alone sits in the crate's `tests/` folder. A test that reads a set or
uses several crates sits in the `src/tests/` crate, in the folder of its
subject:

| Folder | What it holds |
| --- | --- |
| `src/tests/reading/` | Set files as they are read: what is refused, and what opens corrected. |
| `src/tests/playing/` | Sets played into clips: every set and demo, every setting, and songs made to hold one thing each. |
| `src/tests/synths/` | The built-in synths, played as the tracker writes their sounds. |
| `src/tests/wizard/` | Songs the song wizard makes, played through the engine or made from the wizard's page. |
| `src/tests/registries/` | Every part of a sound, known to each layer that uses it. |
| `src/tests/command_line/` | llamatron run as a person runs it. |
| `src/tests/support/` | What the tests share: finding and reading a set, and making a sound. |
| `src/tests/data/` | The sets, in folders by what reads them; the tracker's page tests start from those in `src/tests/data/pages/`. |

No test is built into llamatron. The tests check what the compiler can't: that
a filter stays bounded at full resonance, that a note begins on its exact
sample, that a random number is drawn exactly as before, that a set file reads
back as it was written. One reads the code itself:
`src/synthesis/tests/no_page_names_a_part.rs` fails where a part of a voice or
an effect is named anywhere in the tracker but its tables of ready-made sounds,
so that no page decides by a part's name.

Every test and tool plays silently. Only the program's own start sends the
sound to the computer's sound output and the MIDI to its ports. Anything else
that plays, such as a test pressing Listen or the walk pressing Space, plays
through the same audio callback on a clock of its own. Its sound is thrown
away, its MIDI and FluidSynth ports only record what they are sent, and it
lists no MIDI ports, so no screen depends on the computer. The walk counts a
key that starts something playing as a key that acts. `llamatron-helper
check-sound-outputs` fails where a sound output device is chosen anywhere but
`src/session/src/program_start.rs`, or where the libraries that open the sound
card and MIDI ports are named outside the backend's files that open them.

## The Comparisons

Every example is held to llamatron's own recorded answers.
`make -f Makefile.dev compare STEP=...` puts every example set through one
step and compares what llamatron makes with the answer recorded for the same
file:

| Step | What is compared |
| --- | --- |
| `load`, `layout`, `migrate`, `save` | A set read, written back, moved to today's layout, and saved. |
| `edits`, `pattern_edits` | Each kind of edit made to a set and to its patterns. |
| `render` | Every song played into clips from one seed, each clip's notes. |
| `timeline`, `player` | Real-time playback's events, played from the top and through launches, stops and edits made while playing. |
| `midi`, `live` | Every MIDI file and each Live set, byte for byte. |
| `import` | Each MIDI export and each MIDI example imported again. |
| `wav` | The WAV export of each song played only on the built-in synths, byte for byte, run when the synths, the exporters or the examples change. |

Each step is a subcommand of the helper, `llamatron-helper compare-STEP`
(`compare-pattern-edits` for `pattern_edits`), which answers the sets on a
thread for each core, so a step takes a second or two. The screens are held
by the screenshots, whose changes each push shows, and by the screens' test,
not by a comparison. The answers are committed in
`development/comparisons/answers/` and changed only by
`--record-approved-export-change`. One file there, `checksums.json`, names
each set by its place and holds one checksum for each of its steps. An answer
is stored in the smallest way that still holds it:

| Step | Stored as |
| --- | --- |
| `render` | The notes whole, as text that git diffs line by line, in a file named for the set. |
| `layout`, `migrate`, `save` | Nothing, where the answer is the set's own text; otherwise a checksum. |
| Every other step | The answer's SHA-512 checksum. |

A saved set is held to the set's own file: as text first and, where the text
differs, as the data both read back as, so that formatting alone fails
nothing. A checksum says that an answer changed, and not where.

## The Walk and the Screens' Test

`llamatron-helper check-screens SET ...` walks the program by itself. From the main
screen, on every page and dialog it reaches, it presses every key the page
offers, once at each kind of place, as the page says what its cursor is on: a
clip or a scene's name on Arrange, each field of a settings page, each kind of
generator. Each place is rebuilt from the set afresh by pressing the keys that
reach it, so no place sees what another did, and the places a step deeper are
reached side by side. On four sets it reaches about 26,000 places on 43 pages
in about 20 seconds.

The push runs it as the screens' test (`make -f Makefile.dev test-screens`): a key that panics anywhere,
a layout that breaks at 80x24 or 160x50, or a key the legend offers that does nothing fails the push, with the
keys that reach it. The same walk writes
`.claude/reference/KEYMAP.md` (`make -f Makefile.dev keymap`).

## Screenshots

`make screenshots` takes the documents' screenshots: llamatron
opens each shot's set, presses the keys that reach its screen, and writes the
screen as an SVG picture of a terminal, plain text that git keeps well. The
documents are rebuilt, and the screenshots retaken, only before a push.

## Writing a Test

- Test a behavior once, at the layer a person meets it, and nothing the
  compiler already guarantees.
- A behavior every component of a kind must keep is tested once, by a walk
  of the kind's registry; a bug found on one component that any other could
  have is added to that walk.
- A test of a page reaches its place by what is under the cursor, never by
  counting key presses, so that it still works when a field is added above.
- A test of a page reads the screen through the one shared reader, the crate
  `src/screen_reader/`: what a line shows, the row the cursor is on, the
  selected button, a dialog's title, the status line and what the legend
  offers, a name drawn whole or cut short, and moving the cursor until it is
  on a row, a tab, a cell or a button. The screenshot tool reaches its places
  through the same reader. A question it cannot answer yet is added to it
  rather than asked by hand.
- Name every value a test uses, such as `let seed = 7;`, and take limits from
  the program's own constants.
- Check a named thing, the set's data, the status line or a field's value,
  rather than a whole screen.
- A bug fixed comes with the test that would have caught it.

## The rest of the testing rules

These hold beside the testing rules of `CLAUDE.md`. Every statement is a must unless marked *may*.

- Page tests that read a page hold screens, with no whole-screen baseline. The key tour keeps its test (every key on every page, no panic) and the key map's walk.
- Check a rename, moved setting, new default or migration with a scratch test in the scratch folder, meeting every rule a committed test meets. It *may* be copied beside a crate's tests only while it runs; never committed. A general test holds what lasts of it.
- A shortcut applying only under a condition has tests of both paths.
- The render plays every setting a page can write; `src/tests/playing/every_setting.rs` holds this by writing each setting of every object's table and exporting the set.
- A built-in synth's control, engine or effect is tested as a person plays it: the sound the tracker writes, through `sound_spec`, compiled and played by the backend, in `src/tests/synths/`, the walks of every control in `controls.rs` and one component's tests in a file named for it, showing every setting, when moved, changes the sound, and an effect is heard at full Mix. A backend test fed a hand-written spec never stands alone.
- A test asserts on a named part (the set's data, the status line, a field's shown value), never a whole screen.
- At every place the key tour reaches, at 80x24 and 160x50, the layout tests show: no line overflows, every box joint meets its neighbors, the focused layer has one cursor, a column's values start in line, a table's widths hold as its values step, the legend and F1 fit 80x24. Each low-level widget has unit tests of its widths, joints, scrolling and search.
- A test starts from a test scenario. Its shared helper builds the set through the model's own operations, as pages do, never by assembling the file's data, which only a test of reading or writing a file *may* start from.
- A test of one crate's behavior alone uses the crate's public contract, in its `tests/` folder; a test that reads a set or uses several crates sits in the `src/tests/` crate. An inline unit test *may* reach its own module's private parts, nothing further.
- Check a written file by reading it back, never by matching its text. A test of a random outcome sets a seed.
- Every component a page offers has a screenshot of its settings (every type of oscillator, filter, Amp setting, envelope type, modulator and effect, every built-in generator enabled on a track, one for each mode whose settings differ, and the import and export pages), on the component's own documents page and its kind's index page, added in the same change as the component. A test walks the registries and fails for a component with no screenshot.

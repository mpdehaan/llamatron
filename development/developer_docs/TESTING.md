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

A unit test sits inside the file it tests, in a `tests` module at the bottom,
and a test of one crate alone in the crate's `tests/` folder. A test that
reads a set or uses several crates sits in the `src/tests/` crate, in the
folder of its subject:

| Folder | What it holds |
| --- | --- |
| `src/tests/reading/` | Set files as they are read: what is refused, and what opens corrected. |
| `src/tests/playing/` | Sets played into clips: every set and demo, every setting, and songs made to hold one thing each. |
| `src/tests/synths/` | The built-in synths, played as the tracker writes their sounds. |
| `src/tests/registries/` | Every part of a sound and every kind of generator, known to each layer that uses it. |
| `src/tests/command_line/` | llamatron run as a person runs it. |
| `src/tests/support/` | What the tests share: finding and reading a set, and making a sound. |
| `src/tests/data/` | The sets, in folders by what reads them; the tracker's page tests start from those in `pages/`. |

No test is built into llamatron. The tests check what the compiler can't: that
a filter stays bounded at full resonance, that a note begins on its exact
sample, that a random number is drawn exactly as before, that a set file reads
back as it was written. One reads the code itself: `src/parts/tests/no_part_names_another.rs`
fails where a part of a voice or an effect is named outside its own folder
and its kind's files, or anywhere in the tracker but its tables of ready-made
sounds, so that no part or page decides by another part's name.

## The Comparisons

llamatron replaced a Python program, and it is still held to that program's
last answers, frozen before the Python retired, in
`development/py_legacy/frozen_test_data/`. `make -f Makefile.dev compare STEP=...` puts
every example set and test set through one step and compares what llamatron
makes with what the Python made of the same file:

| Step | What is compared |
| --- | --- |
| `load`, `layout`, `migrate`, `save` | A set read, written back, moved to today's layout, and saved. |
| `edits`, `pattern_edits` | Each kind of edit made to a set and to its patterns. |
| `render` | Every song played into clips from one seed, each clip's notes. |
| `timeline`, `player` | Real-time playback's events, played from the top and through launches, stops and edits made while playing. |
| `midi`, `live` | Every MIDI file and each Live set, byte for byte. |
| `import` | Each MIDI export and each MIDI example imported again. |
| `wav` | The WAV export of each song played only on the built-in synths, byte for byte; held to llamatron's own answers alone, and run when the synths, the exporters or the examples change. |
| `screens` | The Python's key tour pressed into llamatron, every screen at 80x24 and 160x50, text and styles. |

Each step but `screens` is a subcommand of the helper, `llamatron-helper
compare-STEP` (`compare-pattern-edits` for `pattern_edits`), which answers the
sets on a thread for each core, so a step takes a second or two; `screens` is
`development/scripts/compare_llamatron.py`, whose `llamatron-helper serve`
processes answer set after set on their pipes. A set changed or made since
the answers were frozen is held to llamatron's own answers, committed in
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
nothing. A checksum says that an answer changed, and not where. The screen
tour's agreed differences are kept in `development/comparisons/screens/`.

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
- A test of a page reaches its place by what is under the cursor, never by
  counting key presses, so that it still works when a field is added above.
- A test of a page reads the screen through the one shared reader,
  `src/tracker/src/testing/screen_reader.rs`: what a line shows, the row the cursor
  is on, the selected button, a dialog's title, the status line and what the
  legend offers, and moving the cursor until it is on a row. A question it
  cannot answer yet is added to it rather than asked by hand.
- Name every value a test uses, such as `let seed = 7;`, and take limits from
  the program's own constants.
- Check a named thing, the set's data, the status line or a field's value,
  rather than a whole screen.
- A bug fixed comes with the test that would have caught it.

The rules in full are in `.claude/rules/TESTING.md`.

# Testing

How llamatron is checked: what to run, and how each check works. The
[Developer Guide](DEVELOPER_GUIDE.md) says how the code is put together.

## Running the Checks

```
make -f Makefile.dev check                                 # before a commit: the functional tests of what changed since the branch left main
make -f Makefile.dev land                                  # the only way onto main, one landing at a time: the rebase, the integration tests, the fast-forward and the release build
make -f Makefile.dev test                                  # the Rust's own tests
make -f Makefile.dev compare STEP=render                   # one comparison step
```

`make -f Makefile.dev check` first runs the checks that take seconds, then
rustfmt and clippy, the tests and a build of its own side by side, then the
comparisons of the exports the changed crates can affect, side by side on
that build. On a branch other than `main` it runs the functional tests: the
tests of every crate changed since the branch left `main` and of every crate
that depends on one, chosen by nextest's `rdeps()` from the workspace's own
dependencies. The tests crate runs by its folders: `src/tests/folder_crates.txt`
names the crates each folder uses, and a folder runs where one of them, or a
crate it depends on, changed. A change to the window walks its main paths and
leaves the page walk and the tours to the integration tests. A change to the
window also checks the page's TypeScript as the Rust is checked: its types
with TypeScript, its lint with ESLint and typescript-eslint
(`src/ux/tauri/web/eslint.config.js`), and its layout with Prettier.
`make -f Makefile.dev land` lands one branch at a time: a second landing waits
for the first to end, for two hours at most. It rebases the branch onto
`main`, then runs the integration tests on the result: every test, the page
walk, every tour and main path, and every comparison. It then moves `main`
forward to the branch and builds the release. If `main` moved while the tests
ran, it stops without landing and says so, and the landing is run again. On
`main` itself the check runs the integration tests too. The check's build is
as optimized as the release but quick to rebuild; `make build` always makes
the full release, and `make -f Makefile.dev push` tests it. The check prints
each step's time, slowest first, and its exit code says whether everything
passed. `make -f Makefile.dev push` runs every check, whatever changed,
before any push, with the architecture diagram.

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
`choose_sound_output` in `src/playback/src/realtime/backend.rs`, or where the libraries that open the sound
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
| `wav` | The WAV export of each song played only on the built-in synths, byte for byte, run when the synths, playback, the exporters or the examples change. |

Each step is a subcommand of the helper, `llamatron-helper compare-STEP`
(`compare-pattern-edits` for `pattern_edits`), which answers the sets on a
thread for each core, so a step takes a second or two. The screens are held
by the window's tests, not by a comparison. The answers are committed in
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

The walk, the screens' test and the screenshots below were the text UI's.
They moved to `legacy/helper/` with it and no longer run, until the window
has tools of its own; the key map and the screenshots are out of date.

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

## Rules for Tests

The rules every test follows, and which tests run at each level of the work, are in
`.claude/core/TESTING.md`.

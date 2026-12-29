# Testing

How llamatron is checked: what to run, and how each check works. The
[Developer Guide](DEVELOPER_GUIDE.md) says how the code is put together.

## Running the Checks

```
make -f Makefile.dev check                                 # before a commit: the functional tests that what changed since the branch left main needs
make -f Makefile.dev check TESTS='gauge undo'              # the same, and each test whose name contains gauge or undo
make -f Makefile.dev check TESTS=all                       # every test and comparison that a landing runs, without landing
make -f Makefile.dev land                                  # the only way onto main, one landing at a time: the rebase, the integration tests, the fast-forward and the release build
make -f Makefile.dev test                                  # the Rust's own tests
make -f Makefile.dev compare STEP=render                   # one comparison step
```

`development/test_plan.yml` says what each of these runs: every step with its
command, the stages that run it, the steps it waits for, the paths a change
must touch for it to run, and how many seconds it may take.
`llamatron-helper` runs the file. `make -f Makefile.dev` lists every command of
this page:

```
make -f Makefile.dev show-test-plan ARGUMENTS=commit      # what the check would run for the files changed now, each command, and why a step is left out
make -f Makefile.dev show-test-plan ARGUMENTS=land        # the same of a landing
make -f Makefile.dev test-page                            # one of the steps that are run by hand
```

A run saves each step's output, exit code and seconds in a folder of its own,
`scratch/check_steps.*`. It fails where a step fails, where a step is over its
`clock_seconds_limit` both by the clock and in processor seconds, where the
tests step compiles a crate that the build should have compiled, where the file
names a test that is not there, where a line of its `tests_for_code` names a file
or folder that is not there or a word that no test's name contains, where
`TESTS=` gives such a word, and where a test marked `#[ignore]` is missing from
the file's `tests_run_by_hand`. A step over its limit by the clock alone
waited for other programs: the run says that it was not judged and goes on. Where
the file differs from `main`'s, a run says so on its first line, and a landing
prints the difference before it starts.

`make -f Makefile.dev check` first runs the checks that take seconds. It then
builds every crate and every test program once, with the tests' features and
the window's test door, and that one build serves the tests, the window's
main paths and tours, the helper's style checks and the comparisons. Clippy
and the code index build into folders of their own beside it. The short
steps run one after another on one core beside the long ones: rustfmt, the
licenses, the unused dependencies and the page's checks while the build
runs, then the style checks, the check that `docs/CREDITS.md` has the notices
of every library in the Mac app, and the comparisons of the exports the changed
crates can affect. The tests, the window's walks and the code index run side
by side meanwhile. Every run records each test's time in
`src/target/nextest/default/junit.xml`. The plan's `tests_sharing_threads`
lists, by hand, the tests that share their work among threads by
themselves: each takes the place of two tests and starts before the rest, so
that no long test runs last by itself. A new test of that kind goes into the
list.

The check, the landing and the push work out how many cores to use from the
computer they run on: every core up to 8, and on a larger computer all but 3,
never fewer than 8. So a computer of 4 cores uses 4, one of 10 uses 8, and one
of 20 uses 17. The helper sends that number to every program it starts, as
cargo's build jobs in `CARGO_BUILD_JOBS` and as the tests that run side by side
in `NEXTEST_TEST_THREADS`. A person who sets one of the two variables replaces
its number. While tests that share their work among threads run, a run can use
more cores than the number. The first build of the helper itself, which works
the number out, uses every core.

The check also records how long each of these tests takes, in a file a day in
the main checkout's `scratch/test_times/`, which every lane's checks share. A
test is a line of fields parted by tabs: when the check started, the lane
(`main` in the main checkout), the test program, the test, its seconds by the
clock and of the processor, and how many tests ran side by side.
`make -f Makefile.dev show-times ARGUMENTS=3` shows the last three days recorded,
and with no number the last one: the least, middle and greatest seconds of each test over
one second of the processor, and the sum of each run of the check.
`make -f Makefile.dev compare-test-times ARGUMENTS=page_walk` compares the
seconds of each test whose name contains `page_walk` before and after the change in the folder it runs
in: the middle of its last five times recorded before `main` came to the commit
the change starts from, and the middle of the last five since. Both come from
runs of the check, so that a test's neighbors slow it as much in both.

On a branch other than `main` the check runs the functional tests: those that the
files changed since the branch left `main` need. The plan's `tests_for_code`
says which they are. Each line names a file or folder and parts of the names of
its tests: `src/tests/wizard: ["wizard::"]` runs each test whose name contains
`wizard::` where a file in that folder changed. A file takes the nearest line
above it, the one with the longest path, and no other. A file that no line
covers, such as `src/Cargo.lock` or a file of `src/math`, runs every functional
test. `TESTS='gauge undo'` adds the tests whose names contain one of those words
and never leaves one out, and `TESTS=all` runs what a landing runs. A new file
or folder whose tests differ from those of the folder it is in gets a line, and
a renamed test its new word.

The walk of every engine's every note runs only in the integration tests: each
engine at its defaults playing each note of its
suggested range a quarter second, held to the level between neighboring
notes, its tuning, the energy folded back under a note and the pitch limits.
The folded energy is read with the Filter slot empty, since a filter that
saturates makes difference tones of its own from detuned oscillators.
A change to the application
walks its main paths and leaves the page walk and the tours to the integration
tests. A change to the application also checks the page's TypeScript as the Rust is checked: its types
with TypeScript, its lint with ESLint and typescript-eslint
(`src/ux/tauri/web/eslint.config.js`), and its layout with Prettier.
`make -f Makefile.dev land` lands one branch at a time: it is refused while
another landing runs, and goes on where that one was killed. It rebases the
branch onto `main`, then runs the integration tests on the result: every test,
the page walk, every tour and main path, and every comparison. It then moves `main`
forward to the branch and builds the release. If `main` moved while the tests
ran, it stops without landing and says so, and the landing is run again. On
`main` itself the check runs the integration tests too. One test is run only
by hand, with `make -f Makefile.dev test-boot-frames`: it times the frames of
the window's boot, which any other work of the computer lengthens. No check,
landing or push runs it. The check's build is
as optimized as the release but quick to rebuild; `make build` always makes
the full release, and `make -f Makefile.dev push` tests it. The check prints
each step's time, slowest first, and its exit code says whether everything
passed. It fails where a file it reads changed while it ran.
`make -f Makefile.dev push` runs every check, whatever changed, before any
push, with the architecture diagram.

Claude's work on code runs in a work lane, a git worktree in
`scratch/worktrees/`, and one lane is open at a time.
`make -f Makefile.dev open-lane ARGUMENTS=LANE` opens it, making its worktree at
`scratch/worktrees/LANE` where it has none, and is refused while another lane
is open. `make -f Makefile.dev close-lane ARGUMENTS=LANE` closes it and leaves
its worktree and its branch as they are. The open lane's name is in the main checkout's
`scratch/open_lane`. The hook that reads
each of Claude's shell commands before it runs
(`llamatron-helper check-shell-command`) refuses a build, a test, a check, a
comparison, a landing or `make -f Makefile.dev push` started from the worktree
of a lane that is not open, typed as a command or in a command substitution,
handed to a shell with `sh -c` or to `eval`, or started by a script in
`scratch/`, a shell's or Python's, that the command runs; it also refuses a
`git worktree add` or `git worktree move` that would put a worktree outside
the main checkout's `scratch/worktrees/`.

## The Rust's Own Tests

A unit test sits with the one thing it tests: in a `tests` module at the
bottom of that component's file, or in a `tests.rs` beside it where the tests
are long. A page's tests sit beside the page, one file for the whole page and
one for each tab or part with tests of its own, such as `kit_keys_tests.rs`. A file
for a kind (every effect, every filter) holds only tests that walk the kind's
registry; a test of one component sits in that component's folder. A test of
one crate alone sits in the crate's `tests/` folder. A test that reads a set or
uses several crates sits in the `src/tests/` crate, in the folder of its
subject:

| Folder | What it holds |
| --- | --- |
| `src/tests/reading/` | Set files as they are read: what is refused, and what opens corrected. |
| `src/tests/playing/` | Sets played into clips: every set and demo, every setting, and songs made to hold one thing each. |
| `src/tests/synths/` | The built-in synths, played as the session writes their sounds. |
| `src/tests/wizard/` | Songs the song wizard makes, played through the engine or made from the wizard's page, and the styles they are made from. |
| `src/tests/registries/` | Every part of a sound, known to each layer that uses it. |
| `src/tests/support/` | What the tests share: finding and reading a set, and making a sound. |
| `src/tests/data/` | The sets, in folders by what reads them; the tests of the pages start from those in `src/tests/data/pages/`. |

No test is built into llamatron. The tests check what the compiler can't: that
a filter stays bounded at full resonance, that a note begins on its exact
sample, that a random number is drawn exactly as before, that a set file reads
back as it was written. One reads the code itself:
`src/synthesis/tests/no_page_names_a_part.rs` fails where a part of a voice or
an effect is named anywhere in the pages' code but its tables of ready-made sounds,
so that no page decides by a part's name.

Every test and tool plays silently. Only the program's own start sends the
sound to the computer's sound output and the MIDI to its ports. Anything else
that plays, such as a test pressing Listen, plays
through the same audio callback on a clock of its own. Its sound is thrown
away, its MIDI and FluidSynth ports only record what they are sent, and it
lists no MIDI ports, no sound outputs and no audio inputs but the ones that a
test connects, so no screen depends on the computer. No test opens an audio
input of the computer: a test connects an interface and a hardware synth plugged
into it (`src/backend/src/input/testing.rs`), which plays the notes that its MIDI
port is sent. `llamatron-helper check-sound-outputs` fails where a
sound output device is chosen anywhere but in
`src/playback/src/realtime/sound_output.rs`, or where the libraries that open
the sound card and MIDI ports are named outside the backend's files that open
them.

Some forms of Rust are never written. `llamatron-helper check-code-forms`
fails where the code defines a macro of its own, names a function `get_`,
writes `unsafe` outside the files that call the operating system, the
sampler or a hosted plugin, or writes a number as text, such as `"30%"`,
`"100 Hz"` or `"7.5"`: a value is stored as its number and shown by its
kind's one formatter. It reads as text what a person types (the text a call
that presses keys or types is given), a whole number among the other words of
a list (a saved rational among fractions, a name among names), an ordinal such
as `2nd`, a class's hexadecimal identifier, a radix prefix, a chord's suffix,
and the files that read or write numbers as text, which
`development/checks/src/code_forms.rs` lists with the reason for each. `development/scripts/check_repository.sh` fails where `CLAUDE.md`
reaches 4,000 words.

Each crate uses only the crates its line in `.claude/core/CODE.md` names.
`llamatron-helper check-crate-lines` holds each crate's manifest to a table of
the crates each crate may use, in `development/checks/src/crate_lines.rs`, and
holds that table to the lines, so that a change to either shows. A crate used
only by a crate's tests is not counted.

A function that can fail returns its crate's error type, never a text.
`llamatron-helper check-error-types` fails where a function of `src/`
outside the tests fails with a `String` or a `&str`, a window command's left
out, since the page reads its error as a text. It also fails where one
`map_err` argument is written the same in three or more places, a conversion
of one error into another that belongs in a `From` written once.

Five checks report code written more than once, and fail nothing. They are run
by hand and are no part of the commit check. `make -f Makefile.dev
check-duplicate-functions` lists functions that are the same but for their
names and literals. `check-repeated-matches` lists the places that group an
enum's cases alike, `check-repeated-chains` the same calls in a row, and
`check-repeated-closures` the same closure. `check-bool-parameters` lists the
parameters of type `bool`. Each prints every place and how many there are. A
finding accepted as right stands in
`development/checks/src/accepted_findings.txt` with its reason, and a line
there that accepts nothing is reported.

No item stands that nothing uses. `llamatron-helper check-unused-items`
follows names through the source on every commit. The integration tests also
run `development/scripts/dead_code.sh`, which reads rust-analyzer's code
index of the workspace, the uses worked out with their types. One index
covers `src/` and the development tools, made beside the tests in its own
build folder. It fails where
an item nothing uses is not listed apart as one whose use the index may miss.
An item kept on purpose stands in
`development/checks/src/unused_exceptions.txt` with its reason. An item that
only the retired text UI in `legacy/` still names, and that the window's port
still needs, is listed in `development/checks/src/legacy_uses.txt`.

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

Every comparison plays from a fixed seed, so that its answer is the same on
every run. A person's play or export draws a fresh seed each time, which the
Realizer's random choices and the built-in synths' sound both take (each
oscillator's start, drift, noise and the effects' wander), so that no two
plays or exports are exactly alike. The `wav` step gives its fixed seed to
both, and the sound counts its seeds from that one, so that a change to how
the seed is carried leaves every recorded WAV answer as it was.

Each step is a subcommand of the helper, `llamatron-helper compare-STEP`
(`compare-pattern-edits` for `pattern_edits`), which answers several sets at
once, so a step takes a second or two. It takes as many threads as
`CARGO_BUILD_JOBS` says, or one for each core that the check would use where
the variable is not set, and so do the tests that play much sound
(`src/synthesis/src/dsp/threads.rs`). The screens are held
by the application's tests, not by a comparison. The answers are committed in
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
nothing. A checksum says that an answer changed, and not where. A comparison
fails too where it compared nothing, and where a set with a recorded answer
gives none.

## The Song Wizard's Measures

A song wizard's style is judged by sixty songs of it, made from seeds 1 to 60
with every choice as the wizard draws it.
`make -f Makefile.dev show-style NAME="slow blues"` prints what they come to, and
`make -f Makefile.dev show-styles` does so for every style. Each line names a
measure and gives its number, with the number to reach beside it where there
is one: how much louder a chorus is than a verse, how much of a chorus is
silence, how often the tune opens before its chords. A line reads `none` where
no song has what it counts, such as the later solos of songs with one solo.
`make -f Makefile.dev show-measures` lists every measure with one sentence saying
what it counts.

The measures judge songs and stop nothing. They are entries of the groups in
`development/analysis/src/song_measures/registry.rs`, each a name, its
sentence, the number to reach and the function that counts it. A new measure
is one entry there, and a new style is measured with no change.

Two commands show the songs themselves.
`make -f Makefile.dev show-wizard-song-notes ARGUMENTS='"slow blues" 3'` writes
the song of seed 3 as notes to read, section by section and a line a track, each
note by the beat it is written on and its name.
`make -f Makefile.dev show-wizard-subgenre-averages ARGUMENTS='"slow blues"'`
gives the averages of the sixty songs: their tempo, how many are in each key and
of each form, and in each kind of section how often each track plays there and
what.

`make -f Makefile.dev show-style-changes NAME="arena rock"` says what changed in a
style's sixty songs since they were recorded: how many songs changed, at which
tempos and in which sections, and for each track how many songs, sounds and
notes. It ends with the measures of how the songs grow, and it fails on no
change. The records are in `development/comparisons/wizard_songs/`, one file a
style, written by `make -f Makefile.dev record-songs`. A style with no record is
refused with its file's name.

`make -f Makefile.dev show-style-levels NAME="arena rock"` plays twelve songs of a
style offline, or as many as `SONGS=` says, and prints how loud they are as
heard. It opens with the largest change where one section follows another in any
song, the widest song from its quietest section to its loudest, and the bridge
furthest under the section before it, each beside the most a song of the wizard
may change, which `src/song_writing/src/loudness.rs` declares for every style;
then in how many of the songs the limiter acts, for how much of their time and by
how much at most. It goes on with the change of level where one section follows
another, a bridge and an ending against the sections beside them, the five largest changes with what
causes each, each player alone against the band, the velocity of each player's
states, the drums whose hits stand out most, and every section of every song. A
level is the K-weighted, gated loudness of Recommendation ITU-R BS.1770-4, in
LUFS; a section's join is its last two bars against the next one's first two.
A change of level is told by four causes that add up to it: the velocities the
patterns write, found by playing the song again with every note at one velocity;
the notes played; the players who come in or drop out; and the guard that holds
a loud output down. Each player is played alone over the same moments as the
band, so that the players' shares of a change add up to it too. A song takes 25
to 60 seconds of one core, so several styles are best read side by side, each by
a run of its own: FluidSynth plays one song at a time in a program.
`make -f Makefile.dev build-song-wav ARGUMENTS="STYLE SEED FILE"` writes one
of the songs as a WAV file.

`make -f Makefile.dev show-set-levels SETS="examples/learning/12_acid_glide.yml"`
plays each set's current song offline and prints two tables, their columns
parted by tabs. The first has a line for each drum of each scene: how many hits,
their velocity and what sets it, and how far the middle hit stands over the band
and over everything else that sounds at that moment. A hit is its first 100 ms,
K-weighted, read over every frequency and again between 2 and 5 kHz, where the
ear is most sensitive and a sharp drum is heard first. The second has a line for
the band and one for each player alone, before the guard on a loud output: how
loud it is, how much of its energy lies below 100 Hz and from 100 to 200 Hz, how
far it moves a speaker's cone, over the song and over its loudest three seconds,
and the frequency under 200 Hz it is strongest at. A cone moves the further for
the same power the lower the sound, so its travel is each frequency's power over
its square, below 100 Hz. `show-style-levels` prints the same of a style's songs.

Two files in `src/tests/wizard/` ask every style the same questions, of
the sixty songs and of sixty more of each type of song the style lists:

- `players_generators.rs`: does every part of a song play through its
  generator?
- `traits.rs`: is every rhythm the style marks played at its level, and every
  trait it marks heard in its songs? It names the traits that no style marks,
  and it sets each rhythm of the catalog by hand in a style that has another
  trait there and looks for it in the song.

The faults they are known to find stand in
`src/tests/wizard/known_faults.txt`, a line a fault, with what cures it. A
test fails on a fault that is not in the table, and on a line whose fault is
cured until the line is taken out.

## The Application's Tests

The application's tests press keys and make clicks as a person does, and read
what the page then shows. The tests in `src/ux/` do this through one
shared reader of the page's description. The page walk
(`src/ux/src/window/tests/page_walk/`) opens every kind of page and reads
each of its tabs once, and `src/ux/src/window/tests/every_control.rs` uses one gauge, one
number, one choice, one switch, one text and one box of lines in every way a
person can. The end-to-end tests
(`src/ux/tauri/tests/end_to_end/`) run the real page in a headless web engine:
the main paths a person takes, walked by four tests side by side, and the
tours, which stop on every page, tab and dialog and check the layout rules at
each stop (text inside its lines, nothing cut, the cursor visible). A rule that
looked at nothing at every stop of the main path that shows pages at every size
fails it, so that a renamed class cannot silence a rule. Four of the tours walk
Arrange by the arrows on every set and demo, each taking every fourth set found
in their folders, so that a set added later is walked too. Others open every
page a set has, by the model's own list of pages, and press each place of it in
its middle, at both window sizes; and change a value of every kind by keys and
by the pointer, every setting edited as a row of cells in each of its cells.

`make -f Makefile.dev record-window FOLDER=...` records the application: each
of those tests' lights and requests, and a picture of each look the tours
stop at, once a tour, named by what it shows. No other run of the tours saves
a picture. The target first builds all that the tests need, as the commit check
builds it, so nothing is compiled twice. It records the code of the
copy of the repository it runs in, which `make -C COPY` names from any folder.
`make -f Makefile.dev record-main` records main's newest
commit once, into `scratch/records/main_<commit>`, in a worktree that is always
at main. `make -f Makefile.dev compare-window-records ARGUMENTS="BEFORE AFTER"`
prints what differs between two records, so that a change meant to change
nothing a person sees can be shown to do so: each test that differs, each value
that differs by its path in the description (`described.page.tabs[].label`) with
how many tests differ there, and each picture with where on it. It passes over
the web engine's own rounding of a color, one step of 255 up in one run and down
in the next. A picture of something playing, such as Arrange while a song plays,
differs from one record to the next.

The pictures of an instrument's parts are drawn by a thread and arrive in an
earlier description in one run and in a later one in the next. The record writes
each on a line of its own, `part_picture`, under a name for what it is made from
(its part, and a digest of the part's data), and the names of those asked for
after each description, on a line `part_picture_names`. Pictures of one name are
compared with each other, whenever they arrived, and a picture that a test ended
before is passed over. A test that differs only in when such pictures arrived is
not listed: one line says how many such tests there are.

## Screenshots

The user guide's screenshots are pictures of the tours' stops.
`make -f Makefile.dev build-screenshots` makes `docs/screenshots/` from a new
record, through the table (`development/scripts/docs_site/screenshots.txt`) of
each picture and the screenshot it becomes. The website's build runs it first,
so the screenshots are never committed to `main`.

## Rules for Tests

The rules every test follows, and which tests run at each level of the work, are in
`.claude/rules/TESTING.md`.

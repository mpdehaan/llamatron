# Testing

How llamatron is checked: what to run, and how each check works. The
[Developer Guide](DEVELOPER_GUIDE.md) says how the code is put together.

## Running the Checks

```
make -f Makefile.dev check-changes                         # while you work: what your changes can affect, and nothing that has passed on the same files
make -f Makefile.dev check                                 # the whole check: the same, and then the rest, before a landing
make -f Makefile.dev check RECORD='wav midi'               # new answers of these comparisons of the exports, for a change of the music that was asked for
make -f Makefile.dev commit FILES='a b' <<'MESSAGE'        # check-changes, and then the commit of the files named
make -f Makefile.dev land                                  # the only way onto main: the rebase, the check, and a quick build of the program
```

You do not say what to test. `check-changes` takes no file, no test and no
variable: it compares the files with those that it last passed on, names what
changed, and runs what that can affect. It then says how much that is:

```
Files changed since check-changes last passed: 1
  src/ux/src/legend.rs  ux
Runs: page types, rustfmt, style checks; passed on the same files before: licenses
Runs 839 of 2881 tests and 33 of 33 tours: ux 839, ux-tauri 33
Not run: 2042 tests and 0 tours, which passed on files that have not changed.
```

Which tests a file can affect is decided by its crate, so a change of `src/ux`
runs all the tests of that crate and of the crates that use it.

A step that fails prevents only the steps that need it. The run shows the last
lines that each failed step printed, and its last lines name every failure and
every step that did not run. Started again with nothing changed, it says when
everything passed, in about a second. Started twice in one folder, the second
waits for the first. You can stop it at any time: the next one does not repeat the
tests that had passed.

`development/test_plan.yml` says what each of these runs: every step with its
command, the stages that run it, the steps it waits for, the files it reads,
and how many seconds it may take. `llamatron-helper` runs the file.
`make -f Makefile.dev show-test-plan ARGUMENTS=check` prints the command of each
step for the files as they are now, or why it is left out, and starts none.

A run saves what each step prints in a folder of its own,
`scratch/run/check_steps.*`, which is deleted once the run has passed, or else by the next check. It fails
where a step fails, where a step is over its
`clock_seconds_limit` both by the clock and in processor seconds, where the
tests step compiles a crate that the build should have compiled, and where a test
marked `#[ignore]` is missing from the file's `tests_run_by_hand`. A step over its limit by the clock
alone waited for other programs: the run says that it was not judged and goes on.
A landing prints how the file differs from `main`'s before it starts.

`check-changes` builds every crate and every test program once, with the tests'
features and the window's test door, and that one build serves the tests, the
tours of the window's page and the helper's style checks. Clippy
builds into a folder of its own beside it. The short
steps run one after another on one core beside the long ones: rustfmt, the
licenses, the unused dependencies and the page's checks while the build
runs. After the build, `llamatron-helper check-style` runs the checks of the
code's style side by side on the computer's cores, among them the check that
`docs/CREDITS.md` has the notices of every library in the Mac app. The tests and
the tours run meanwhile, each in a process of its own. Those that took the longest
by the times recorded start first, so that no long test runs last by itself.

The whole check runs `check-changes` first and stops where that fails. Then it
checks what the repository's files promise, compiles the program without its
tests, and runs the comparisons of the exports one after another, each sharing
the example sets among the cores.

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
the main checkout's `scratch/test_times/`, which every lane's checks share, and
deletes a file that is 14 days old. A
test is a line of fields parted by tabs: when the check started, the lane
(`main` in the main checkout), the test program, the test, its seconds by the
clock and of the processor, and how many tests ran side by side. Each step of
the check, a landing or the push has a line too, with the word `step` in place
of the test program, and so has each build that `Makefile.dev` runs.
`make -f Makefile.dev show-times ARGUMENTS=3` shows the last three days recorded,
and with no number the last one: the least, middle and greatest seconds of each step over
one second by the clock, the same of each test over
one second of the processor, and the sum of each run of the check.

What has passed does not run again on the same files. The check
records each step and each test that passes, and a later run, in any lane, leaves
it out where all that it reads is the same: the files it reads as they are on
disk, committed or not, its command, how it is built, and the versions of Rust,
Node and FluidSynth. So the check in a landing runs nothing again where it has
passed on the branch and `main` has not moved. A test reads every file of its
crate and of the workspace's crates that its crate uses, as cargo lists them, and
the paths that the plan's `test_programs_read` names. A change of a crate low in
the program, such as `src/math`, runs almost every test. A step reads what its
lines `reads` and `reads_crates` name, and a step with neither line runs every
time. The passes are in the main checkout's `scratch/check_passes/`, for 14
days; deleting that folder makes the next run do everything. A step run by hand
always runs. A test that begins to read a file outside its crates needs a line in
`test_programs_read`: without it, a change of that file alone does not run the
test.

A test that takes too long fails. A tour may take 15 seconds by the clock, and any
other test 10 seconds of processor time:

```
FAILED tests: took 12.4 s of processor time, limit 10: window::tests::clear_key::the_legend_offers_clear
```

The limits are in `test_time_limits` in the plan. The tests that already took
longer are listed there, each with its own limit. A limit can go down, but not up,
and no test can be added to the list: make the test faster, or split it.

The walk of every engine's every note plays each
engine at its defaults, each note of its
suggested range a quarter second, and checks the level between neighboring
notes, its tuning, the energy folded back under a note and the pitch limits.
The folded energy is read with the Filter slot empty, since a filter that
saturates makes difference tones of its own from detuned oscillators.
The page's TypeScript is checked as the Rust is: its types
with TypeScript, its lint with ESLint and typescript-eslint
(`src/ux/tauri/web/eslint.config.js`), and its layout with Prettier.

`make -f Makefile.dev commit` runs `development/scripts/check_repository.sh` and
`check-changes`, and commits the files named once both have passed. On `main`
itself it runs the whole check. It commits nothing where another file that the
check reads has changed and is not named, so that what is committed is what was
tested:

```
commit: not committed: also changed and not named: src/ux/src/legend.rs
commit: not committed: check-changes failed: style_checks
```

`make -f Makefile.dev land` lands one branch at a time: a second landing waits
for the first. It rebases the branch onto `main` and runs the check on the
result. It then builds the program with the check's own settings, which are quick
to build, moves `main` forward to the branch and puts that program in the place
of `make build`'s, so that `./llamatron.sh` opens the code just landed. If
`main` moved while the check
ran, it stops without landing and says so, and the landing is run again. One test
is run only by hand, with `make -f Makefile.dev test-boot-frames`: it times the
frames of the window's boot, which any other work of the computer lengthens. No
check, landing or push runs it. The check's build is
quick to rebuild, and its program is larger and most of its sound code a few
percent slower than the full release, which `make build`, the push and
`make -f Makefile.dev show-headroom` always build. The check's exit code says
whether everything passed. It fails where a file it reads changed while it ran.
`make -f Makefile.dev push` runs no check and no test. It raises the version
where the Rust changed, builds the release, commits the architecture diagram
where it changed, builds the website from the documents, pushes `main` as it is
and publishes the website. It stops where one of these fails.

Claude's work on code runs in the one work lane, a git worktree at
`scratch/worktrees/lane`. `make -f Makefile.dev open-lane ARGUMENTS=lane` opens
it for the next work, making its worktree where it has none, and moves a branch
that has no work of its own forward to `main`. It is refused while the open lane
has files not committed or commits that `main` has not, so that no work is left
behind on another branch. It opens no lane of another name, also where a worktree
of that name is there. `make -f Makefile.dev close-lane ARGUMENTS=lane`
closes the lane and leaves its worktree and its branch as they are.

`make -f Makefile.dev show-lane` says the state of the open lane and of the main
checkout, as a landing would judge them, and in its last line what may be done
now: the merge, or the one thing that prevents it. It also counts what the check
did since the last landing: how often `check-changes` and the whole check ran, how
many tests ran, and whether one ran twice on the same files. A test that failed
and then passed with no file changed is unreliable, and is named. The counts are in
the main checkout's `scratch/check_runs/`, a file a lane. It changes nothing.

A hook (`llamatron-helper check-shell-command`) reads each of Claude's shell
commands before it runs, with every script that the command starts, and each
file that Claude's editing tools are to write. One table lists the programs that
may run, `ALLOWED_PROGRAMS` in
`development/helper/src/constants/allowed_programs.rs`. The compiler, the tests
and the page's tools are not in it, so each of their jobs is a target of a
makefile: `make -f Makefile.dev check-compiles` says whether the code compiles,
and `make -f Makefile.dev check-page-types` checks the types of the window's
page. The hook also refuses a build, a test, a check, a comparison, a landing or
a push that is started from the worktree of a lane that is not open, a new folder
or file directly in `scratch/` that `development/made_paths.tsv` does not list,
and a call of git that makes, moves or deletes a worktree or a branch, which
`open-lane` does, but for a throwaway worktree in the lane's
`scratch/throwaway/`.

Nothing that Claude types may change what the check records about its own runs:
`scratch/check_passes/`, `scratch/test_times/`, `scratch/check_runs/` and the
folders `scratch/run/check_steps.*`. Reading them is fine. The commands of git
that make or move a commit without the check, such as `git merge` and
`git cherry-pick`, are refused too, and so is a variable set for `make`, as in
`NAME=value make check-changes`. A change to `development/test_plan.yml` is
committed like code, after `check-changes`.

`development/made_paths.tsv` is the one list of what the tools make in a copy of
the repository and what Claude writes there, with what each thing is.
`make clean` deletes what it lists as made by a build or a tool. A merge deletes the worktree's temporary
files, `scratch/run/` and `scratch/tests/`, once `main` has moved. It does not
start where what was made in the main checkout and the worktree takes more than
70 GB, and names the ten largest folders of builds, each of which can be deleted
alone; `output/` and the other worktrees do not count. A merge deletes no build
but those that a newer build of the same thing replaced. At its end it names the
trials that are left in the worktree, and says how much the whole folder of the
repository takes.

## The Rust's Own Tests

A unit test sits with the one thing it tests: in a `tests` module at the
bottom of that component's file, or in a `tests.rs` beside it where the tests
are long. A page's tests sit beside the page, one file for the whole page and
one for each tab or part with tests of its own, such as `kit_keys_tests.rs`. A file
for a kind (every effect, every filter) holds only tests that walk the kind's
registry; a test of one component sits in that component's folder. A test of
one crate alone sits in the crate's `tests/` folder. A test that goes through
every built-in engine, effect or setting, each played alone, is in the
`src/tests_sound/` crate, which uses only the crates that make sound, so that a
change of any other crate runs none of its tests. Any other test that opens a
set, plays a song or uses several crates is in the `src/tests_sets/` crate, in
the folder of its subject:

| Folder | What it contains |
| --- | --- |
| `src/tests_sound/synths/` | A program of its own, for tests that go through every engine, effect or setting: each item is shown as a test of its own, with its name (`synths::controls::every_synth_control_changes_the_sound::effects::chorus`), and the items run side by side. |
| `src/tests_sound/support/` | What every test of a sound shares: making a built-in sound and playing it, the settings tried of each, and the making of a test for each item of a list. |
| `src/tests_sets/reading/` | Set files as they are read: what is refused, and what opens corrected. |
| `src/tests_sets/playing/` | Sets played into clips: every set and demo, every setting, and songs made to test one thing each. |
| `src/tests_sets/synths/` | The built-in synths, played as the session writes their sounds. |
| `src/tests_sets/item_tests/` | A program like that of `src/tests_sound/`, for tests that go through a list and open a file or play a song, such as every preset. |
| `src/tests_sets/registries/` | Every part of a sound, known to each layer that uses it. |
| `src/tests_sets/support/` | What the tests share: finding and reading a set, and making a song. |
| `src/tests_sets/data/` | The sets, in folders by what reads them; the tests of the pages start from those in `src/tests_sets/data/pages/`. |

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
by hand and are no part of the check. `make -f Makefile.dev
check-duplicate-functions` lists functions that are the same but for their
names and literals. `check-repeated-matches` lists the places that group an
enum's cases alike, `check-repeated-chains` the same calls in a row, and
`check-repeated-closures` the same closure. `check-bool-parameters` lists the
parameters of type `bool`. Each prints every place and how many there are. A
finding accepted as right stands in
`development/checks/src/accepted_findings.txt` with its reason, and a line
there that accepts nothing is reported.

`make -f Makefile.dev check-window-tests` reads the tests of the window and
the walks of the real page, and fails nothing. It lists each place that does
not act or find a thing as a person does: one that reads a field, the lights
or the page's address of the window, writes a place by hand, names an arrow
key, sends an input that the test built, or defines a helper that presses keys
on a window without the tests' reader. A test of the arrows names one with the
reader's `arrow_to`, which presses it once and fails unless the cursor is then
on the thing named, or `arrow_at_edge`, which fails unless the cursor stays
where it was. Then it counts the tests, the assertions and such places of each
file.

No item is left that nothing uses. `llamatron-helper check-unused-items`
follows names through the source on every commit.
`make -f Makefile.dev unused-code-scan` finds more: it reads rust-analyzer's
code index of the workspace, the uses worked out with their types. It takes
minutes, and it is run only when a person asks for it. One index
covers `src/` and the development tools, made in its own
build folder. The scan fails where
an item nothing uses is not listed apart as one whose use the index may miss.
An item left in on purpose is in
`development/checks/src/unused_exceptions.txt` with its reason.

## The Comparisons

Every example is compared with llamatron's own recorded answers. Each step of the
check puts every example set through one kind of work and compares what llamatron
makes with the answer recorded for the same file:

| Step | What is compared |
| --- | --- |
| `load`, `layout`, `migrate`, `save` | A set read, written back, moved to today's layout, and saved. |
| `edits`, `pattern_edits` | Each kind of edit made to a set and to its patterns. |
| `render` | Every song played into clips from one seed, each clip's notes. |
| `timeline`, `player` | Real-time playback's events, played from the top and through launches, stops and edits made while playing. |
| `midi` | Every MIDI file, byte for byte. |
| `import` | Each MIDI export and each MIDI example imported again. |
| `wav` | The WAV export of each song played only on the built-in synths, byte for byte. |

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
`make -f Makefile.dev check RECORD='STEP ...'`, which runs the subcommands of the
steps named with `--record-approved-export-change`. One file there, `checksums.json`, names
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

## How Loud a Set's Players Are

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
its square, below 100 Hz.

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
fails it, so that a renamed class cannot silence a rule. A tour uses one of each
kind of thing: one field of each kind and one row of each kind of cell, changed
by the pointer, and one drag of each kind. The tests in `src/ux/` test what the
keys do, and use the others, without the page. One tour walks Arrange by the
arrows on a set of each shape, chosen from all the sets and demos: each choice
of empty parts, the most scenes and the most tracks. Others open every page a
set has, by the model's own list of pages, and look at the middle of each place
of it, at both window sizes: the place is on the glass there, with nothing over
it.

While they run in the check, the tests in `src/ux/` write down what the window
describes, its lights and what it asks of the engine, one file a test. Once they
have passed, the check compares these files with those of `main` and prints what
differs, so that a change meant to change nothing a person sees can be shown to
do so: each test that differs, and each value that differs by its path in the
description (`described.page.tabs[].label`) with how many tests differ there, or
"the window shows the same as main in every test". A difference does not fail the
check, since only a person knows whether it was meant.

Where a file of the page itself (`src/ux/tauri/`) differs from `main`'s, the tours
also take the pictures that two tables ask for, and the check says which of them
differ from `main`'s and where. One table names the user guide's screenshots
(`development/scripts/docs_site/screenshots.txt`), the other the looks that no
screenshot shows (`src/ux/tauri/tests/end_to_end/looks.txt`), each with what it
alone shows. A stop has a name, and its picture is taken where a table has that
name; every other stop only checks the rules of the layout. A name in a table
that no stop of its tour has is a problem that the tour reports. Any other change
takes no picture: the page only draws
what the window describes, so a picture then changes only where a description
does. The comparison passes over the web engine's own rounding of a color, which
differs by up to two steps of 255 between two runs. A picture of something that
moves, such as Arrange while a song plays, looks different in each run. The table
gives it a name that ends in `.moving.png`, and the check says only how many of
these differ. Any other picture is taken once nothing on the page moves. The
pictures of `main` are those of the last landing that changed the page, and the
check names their commit.

`check-changes` prints the folder that the tours save their pictures in, a folder
a tour. The whole check compares them with `main`'s.

What follows the time is not in the record: the lights and the clock while
anything plays or blinks, that Play is lit, and what the window describes while
an export runs. So a change of these alone, such as the words beside an export's
progress, is not reported. Two records of a test are the same where both show the
same things at some moment. Where only the moments or their number differ, as
where a preview ended one key earlier, the check names the tests on one line.

The files are in the main checkout's `scratch/records/`, the descriptions in a
folder of their own and the pictures in another, each named for the files that its
tests read. A landing makes the branch's folders `main`'s. The file `in_use` there
says which folders the last check of the main checkout and of each worktree uses. A
check deletes only the folders that are not `main`'s and that none of them uses; a
worktree that is gone uses none. A test's descriptions come into the record when
the test ends.

The pictures of an instrument's parts are drawn by a thread and arrive in an
earlier description in one run and in a later one in the next. The record writes
each on a line of its own, `part_picture`, under a name for what it is made from
(its part, and a digest of the part's data), and the names of those asked for
after each description, on a line `part_picture_names`. Pictures of one name are
compared with each other, whenever they arrived, and a picture that a test ended
before is passed over. Two names of one part whose pictures are the same count as
one name.

## Screenshots

The user guide's screenshots are pictures of the tours' stops.
`make -f Makefile.dev build-screenshots` makes `docs/screenshots/` from new
pictures, through the table (`development/scripts/docs_site/screenshots.txt`) of
each picture and the screenshot it becomes, and then deletes those pictures. The
pictures that the check compares stay. The website's build runs it first,
so the screenshots are never committed to `main`.

## Rules for Tests

The rules every test follows, and which tests run at each level of the work, are in
`.claude/rules/TESTING.md`.

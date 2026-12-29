// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the helper prints for a person: each subcommand's arguments and what it does, and its refusals.

pub(crate) const MSG_FILES_ARGUMENTS: &str = "[FILE ...]";

pub(crate) const MSG_CHECK_BOOL_PARAMETERS: &str =
    "Each parameter of type bool of the program's functions, but for a method that stores the value it is given \
and the implementation of a trait the program does not define; the files named, or else every Rust file of src/ that \
holds no tests. It reports, and fails nothing.";
pub(crate) const MSG_CHECK_DUPLICATE_FUNCTIONS: &str =
    "Each function of the program that another repeats after its names are renamed one for one and its literals \
changed, of 40 tokens or more and no table of one match, the implementations of a trait apart; the files named, or \
else every Rust file of src/ that holds no tests. It reports, and fails nothing.";
pub(crate) const MSG_CHECK_REPEATED_CHAINS: &str =
    "Each run of two or more calls in a chain written in several places: of the program's own methods in three or \
more, of any others with the same arguments in five or more; the files named, or else every Rust file of src/ that \
holds no tests. It reports, and fails nothing.";
pub(crate) const MSG_CHECK_REPEATED_CLOSURES: &str =
    "Each closure of eight tokens or more written the same in three or more places; the files named, or else every \
Rust file of src/ that holds no tests. It reports, and fails nothing.";
pub(crate) const MSG_CHECK_REPEATED_MATCHES: &str =
    "Each match, matches! and let of a pattern that may fail that groups an enum's cases as others do in three or \
more places outside the enum's own file and impl blocks; the files named, or else every Rust file of src/ that holds \
no tests. It reports, and fails nothing.";
pub(crate) const MSG_CHECK_CODE_FORMS: &str =
    "No macro of the code's own, no function named get_, and no unsafe outside the \
files that call the operating system, the sampler or a hosted plugin, test code included; the files named, or else every Rust \
file of src/ and development/.";
pub(crate) const MSG_CHECK_CRATE_LINES: &str =
    "No crate of the program using a crate its line in .claude/core/CODE.md \
(\"Crates\") does not name, and no difference between those lines and the checks' table of crates; the workspace's \
folder and the rules file named, or else src/ and .claude/core/CODE.md.";
pub(crate) const MSG_CHECK_CRATE_LINES_ARGUMENTS: &str = "[WORKSPACE RULES]";
pub(crate) const MSG_CHECK_DEAD_CODE: &str =
    "By crate, the program's items nothing uses and those only tests reach, read \
from rust-analyzer's code indexes; those whose use the index may miss listed apart. Run by make -f Makefile.dev \
unused-code-scan, which writes the indexes.";
pub(crate) const MSG_CHECK_DEAD_CODE_ARGUMENTS: &str = "INDEX.scip ...";
pub(crate) const MSG_CHECK_ERROR_TYPES: &str =
    "No function of the program that fails with a text where it would return its \
crate's error type, a window command's left out, and no conversion of an error written the same in three or more \
places; the files named, or else every Rust file of src/ that holds no tests.";
pub(crate) const MSG_CHECK_IMPORT_GROUPS: &str =
    "Each file's use lines in their three blocks, a module's names on one \
line, and no name taken through a parent module; the files named, or else every Rust file.";
pub(crate) const MSG_CHECK_LINT_LIMITS_ARGUMENTS: &str = "[OLDER NEWER]";
pub(crate) const MSG_CHECK_LINT_LIMITS: &str =
    "No crate's clippy.toml limits raised since the last commit, or NEWER's \
against OLDER.";
pub(crate) const MSG_CHECK_MAIN_PATHS: &str =
    "The window's main paths walked on every commit to the window: their tests \
never ignored or filtered, every step of the walks kept, and the commit check running them.";
pub(crate) const MSG_NO_ARGUMENTS: &str = "";
pub(crate) const MSG_CHECK_NAMED_VALUES_ARGUMENTS: &str = "[--everything] [FILE ...]";
pub(crate) const MSG_CHECK_NAMED_VALUES: &str =
    "Every value typed in place where a named constant belongs: in the lines \
the working tree adds, in the files named, or in every file with --everything.";
pub(crate) const MSG_CHECK_OBJECT_PRIVACY: &str =
    "No object with settings offering a getter or setter of its own that only \
reads or stores one setting, and no setting reached by its word in the file outside the settings library; the files \
named, or else every Rust file of src/.";
pub(crate) const MSG_CHECK_RETIRED_NAMES: &str =
    "No name or comment pointing at the retired program; the files named, or \
else every Rust file of src/.";
pub(crate) const MSG_CHECK_SETTING_KEYS: &str =
    "No declared setting that no object of its crate lists, and no optional \
setting naming a default; the files named, or else every Rust file of src/.";
pub(crate) const MSG_CHECK_SOUND_OUTPUTS: &str =
    "No sound output device chosen outside the program's start, and no library \
that opens the sound card or MIDI ports named outside the backend's files that open them; the files named, or else \
every Rust file of src/ and development/.";
pub(crate) const MSG_CHECK_TOUCHED_FUNCTIONS: &str =
    "Every function the working tree changes held whole to the counted \
rules of a function's shape; the files named, or else the changed files.";
pub(crate) const MSG_CHECK_TYPE_NAMES: &str =
    "No two structs, enums or traits sharing a name, test code included; the \
files named, or else every Rust file of src/ and development/.";
pub(crate) const MSG_CHECK_UNUSED_ITEMS: &str =
    "Every public item that nothing names; the files named, or else every \
Rust file.";
pub(crate) const MSG_COUNT_CODE_LINES_ARGUMENTS: &str = "BEFORE AFTER";
pub(crate) const MSG_COUNT_CODE_LINES: &str =
    "The lines of code of each crate at two commits and how far they moved, program and tests apart, and of all crates \
together: Rust, TypeScript and style sheets, without blank lines, comments and generated files.";
pub(crate) const MSG_SORT_RUST_IMPORTS_ARGUMENTS: &str = "FILE ...";
pub(crate) const MSG_SORT_RUST_IMPORTS: &str =
    "Puts the imports of the files named in the order check-import-groups asks for, the names of one module in one \
line, and writes each file as rustfmt does; prints each file it changes.";
pub(crate) const MSG_CHECK_SHELL_COMMAND: &str =
    "Claude Code's hook before every shell command: refuses a build, the \
check or a format followed by ;, && or ||, the check piped, a commit in any form but a call that starts with the \
commit script and each file's path typed out, git add outside a rebase stopped mid-way, git rm, \
git reset, python3 -c and pgrep, \
echo, printf or a heredoc writing into a file, a write into the repository from the shell, an edit in place of its \
files, an inline script that writes files, and a build, a test, a check, a comparison or a landing started from the \
worktree of a lane that is not open; reads the command as JSON on standard input.";
/// Why the hook refuses each kind of command.
pub(crate) const MSG_FOLLOWED: &str =
    "'{name}' is followed by another command after ;, && or ||, or the \
check by a pipe: run it in a call of its own";
pub(crate) const MSG_WRITES_INTO: &str =
    "it writes {file} in the repository from the shell: edit it with the editing tool";
pub(crate) const MSG_EDITS_IN_PLACE: &str =
    "it edits a file of the repository in place: edit it with the editing tool";
pub(crate) const MSG_CHECK_STALE_BUILD: &str = "Claude Code's hook when a turn would end: keeps \
the turn going, once, while the program is older than the code; reads Claude Code's JSON on standard input.";
/// Why the end-of-turn hook keeps the turn going.
pub(crate) const MSG_BUILD_OLDER: &str =
    "the built program is older than the code: run make build first";
pub(crate) const MSG_INLINE_WRITES: &str =
    "an inline script writes files: to change a file, use the \
editing tool; a script in scratch/scripts/ may only read or measure";
pub(crate) const MSG_GIT_ADD: &str =
    "git add stages files outside a rebase stopped mid-way: name each file to the commit script, which stages it";
pub(crate) const MSG_COMMIT_FORM: &str = "a commit is a call that starts with \
development/scripts/commit.sh, or with git commit -F - -- for rule files alone, the path of each file typed out after \
it with no $(...), variable or *, its message in a heredoc and nothing joined to it";
pub(crate) const MSG_GIT_PUSH: &str =
    "git push is never typed: a push is one of two targets, each run only when the \
user asks for it: make -f Makefile.dev push for this repository, make -f Makefile.dev push-designs for the designs folder";
pub(crate) const MSG_GIT_RM: &str =
    "git rm stages a removal: remove the file with rm on its exact path";
pub(crate) const MSG_GIT_RESET: &str =
    "git reset changes what is staged or undoes work: leave staging to the commit script";
pub(crate) const MSG_PYTHON_INLINE: &str =
    "python3 -c runs an inline script: to change a file, use the \
editing tool; a script in scratch/scripts/ may only read or measure";
pub(crate) const MSG_UNSAVED_SCRIPT: &str = "{name} runs a script from standard input or from outside \
scratch/scripts/: to change a file, use the editing tool; a script in scratch/scripts/ may only read or measure";
pub(crate) const MSG_PGREP: &str =
    "pgrep looks for a process by polling: wait for a background job \
by its completion notice, or by its process id with kill -0";
pub(crate) const MSG_PRINTED_INTO: &str =
    "echo, printf or a heredoc writes {file}: write a file with the editing tool";

pub(crate) const MSG_FOLDER_OUTSIDE_LANE: &str = "cd moves out of the open lane's worktree: the coordinator \
does not change the session's folder while a run is being worked on, and names paths outside it in full instead";
pub(crate) const MSG_LANE_NOT_OPEN: &str =
    "{name} is not open for work on code, so its run hands back to the coordinator";

pub(crate) const MSG_LANE_ARGUMENTS: &str = "LANE";
pub(crate) const MSG_OPEN_LANE_HELP: &str = "Opens a work lane for work on code, named as its folder in \
scratch/worktrees/, making its worktree there (branch LANE, from main, or the branch LANE where it is there \
already) where it has none; refuses it where another is open, naming that one. The open lane is recorded in the main \
checkout's scratch/open_lane.";
pub(crate) const MSG_CLOSE_LANE_HELP: &str =
    "Closes a work lane, whose builds, tests, checks, comparisons and \
landings the hook before every shell command then refuses.";
pub(crate) const MSG_LANE_OPEN: &str = "{name} is open";
pub(crate) const MSG_LANE_CLOSED: &str = "{name} is closed";
pub(crate) const MSG_OTHER_LANE_OPEN: &str =
    "{name} is not opened: {other} is open; close it first";
pub(crate) const MSG_LANE_NOT_A_NAME: &str =
    "{name} is not opened: a lane is named as one folder in scratch/worktrees/";
pub(crate) const MSG_LANE_UNMADE: &str =
    "{name} is not opened: its worktree in scratch/worktrees/ is not made: {error}";
pub(crate) const MSG_WORKTREE_OUTSIDE: &str = "git worktree puts a worktree in {path}, outside \
scratch/worktrees/: make a lane's worktree with llamatron-helper open-lane LANE";

pub(crate) const MSG_COMMIT_DESIGNS_ARGUMENTS: &str = "FILE ...";
pub(crate) const MSG_COMMIT_DESIGNS: &str = "Commits the files named of the designs folder, the git repository \
llamatron_designs beside the main checkout, with the message read from standard input: new files and removed ones too, \
and no other file, whatever else is changed or staged. A file is named by its path from the designs folder or its full \
path; a call that names no file, a folder, a pattern or a file outside commits nothing.";
pub(crate) const MSG_PUSH_DESIGNS: &str =
    "Pushes the branch checked out in the designs folder to the one it follows, \
never by force; where the remote has commits that are not here, it says so and changes nothing.";
pub(crate) const MSG_PULL_DESIGNS: &str = "Merges into the branch checked out in the designs folder the commits of the \
one it follows. Where changes not committed are in the way, or both sides changed the same lines, it names the files \
and leaves the folder as it was.";
pub(crate) const MSG_DESIGNS_PUSHED: &str = "pushed to {name}: {text}";
pub(crate) const MSG_DESIGNS_PULLED: &str = "pulled from {name}: {text}";
/// Why nothing was committed, pushed or pulled in the designs folder.
pub(crate) const ERR_DESIGNS_NOT_A_REPOSITORY: &str = "{path} is not a git repository of its own";
pub(crate) const ERR_DESIGNS_NO_FILES: &str =
    "nothing is committed: name each file of the designs folder to commit";
pub(crate) const ERR_DESIGNS_NO_MESSAGE: &str =
    "nothing is committed: give the commit's message on standard input";
pub(crate) const ERR_DESIGNS_OUTSIDE: &str =
    "nothing is committed: {file} is outside the designs folder";
pub(crate) const ERR_DESIGNS_NOT_A_FILE: &str =
    "nothing is committed: {file} is not a file of the designs folder: name each file, not a folder or a pattern";
pub(crate) const ERR_DESIGNS_FOLLOWS_NONE: &str =
    "the branch checked out in the designs folder follows no branch of a remote";
pub(crate) const ERR_DESIGNS_REMOTE_HAS_MORE: &str =
    "nothing is pushed: {name} has commits that the designs folder does not have";
pub(crate) const ERR_DESIGNS_MERGE_UNFINISHED: &str =
    "nothing is pulled: a merge in the designs folder is not finished";
pub(crate) const ERR_DESIGNS_NOT_PULLED: &str =
    "nothing is pulled, and the designs folder is as it was: {error}";
pub(crate) const ERR_DESIGNS_CONFLICT: &str = "both sides changed the same part of {file}";

pub(crate) const MSG_GENERATE_BOOT_ART_ARGUMENTS: &str = "[FOLDER]";
pub(crate) const MSG_GENERATE_BOOT_ART: &str =
    "The window's boot's art: the circuit board it shows under its \
glass, drawn from a fixed seed as board.jpg, all that never changes, and over it board_live.svg, \
the lights, the red display and the printed words; written to src/ux/tauri/web/art or the folder named.";

pub(crate) const MSG_GENERATE_NOTICES: &str =
    "The notices of docs/CREDITS.md: the copyright lines and the license of every library, font and icon \
built into the Mac app, from src/Cargo.lock and the page's packages, written between the page's two comments for \
them.";
pub(crate) const MSG_CHECK_NOTICES: &str =
    "docs/CREDITS.md has the notices that generate-notices would write; nothing is written.";
pub(crate) const MSG_NOTICES_WRITTEN: &str =
    "docs/CREDITS.md has the notices of {count} libraries, fonts and icons";
pub(crate) const ERR_NOTICES_LICENSE: &str =
    "{name} is under ({text}), which generate-notices does not know: add \
its license to development/helper/src/notices/licenses.rs";
pub(crate) const ERR_NOTICES_TEXT: &str =
    "{name} has no file of its license ({text}), and no other library has one";
pub(crate) const ERR_NOTICES_MARKS: &str =
    "docs/CREDITS.md does not have the two comments that the notices are written between";
pub(crate) const ERR_NOTICES_OLD: &str =
    "the notices in docs/CREDITS.md are out of date: run make -f Makefile.dev build-notices";

pub(crate) const MSG_SHOW_HEADROOM_ARGUMENTS: &str = "[effects | oscillators] [all] [RATE]";
pub(crate) const ERR_HEADROOM_WORD: &str = "show-headroom takes {arguments}, not {text}";
pub(crate) const MSG_SHOW_HEADROOM: &str = "The built-in synths timed against the audio thread's block: the costliest \
of each kind, every one with all, or only the effects' or the oscillators' table, at 44.1 and 48 kHz or the rate given.";
pub(crate) const MSG_SHOW_PICTURES_ARGUMENTS: &str = "TYPE PRESET | SET TRACK";
pub(crate) const MSG_SHOW_PICTURES: &str =
    "An instrument as JSON, each part with its rows as the Instrument page shows them and the points of its \
pictures: a preset of a type of the built-in synth, or a track of a set's first song, by its name.";
pub(crate) const ERR_SHOW_PICTURES_ARGUMENTS: &str = "show-pictures takes {arguments}";
pub(crate) const MSG_SHOW_PICTURE_TIMES_ARGUMENTS: &str = "[SET]";
pub(crate) const MSG_SHOW_PICTURE_TIMES: &str = "How many milliseconds each picture of the Instrument page takes to \
work out, the slowest first, each by the sound it takes longest of: every preset, and the tracks of the set named; a \
picture from a formula may take 5, a measured one 15, and one over 30 lags. In the release build.";
pub(crate) const ERR_SHOW_PICTURE_TIMES_ARGUMENTS: &str = "show-picture-times takes {arguments}";
pub(crate) const MSG_PICTURE_SLOW: &str = "  slow";
pub(crate) const MSG_PICTURE_LAGS: &str = "  LAGS";
pub(crate) const ERR_NO_PRESET: &str = "No preset {name} of the type {kind}";
pub(crate) const ERR_NO_TRACK_IN_SET: &str =
    "No instrument of a track {name} in the set's first song";
/// Why an empty block has no picture.
pub(crate) const MSG_EMPTY_BLOCK_NOT_DRAWN: &str =
    "Nothing is chosen here, so there is nothing to draw.";
pub(crate) const MSG_SHOW_STEP_ARGUMENTS: &str = "STEP SET";
pub(crate) const MSG_SHOW_STEP: &str =
    "What one comparison step makes of a set, printed as the comparisons hold it to \
its answer.";

pub(crate) const MSG_COMPARE_ARGUMENTS: &str =
    "[--only TEXT] [--record-approved-export-change] [--print FILE]";
pub(crate) const MSG_COMPARE_STEP: &str =
    "What llamatron makes of every example at the step the subcommand names, \
held to llamatron's own recorded answers.";
pub(crate) const MSG_COMPARE_ALL_ARGUMENTS: &str = "[--only TEXT]";
pub(crate) const MSG_COMPARE_ALL: &str =
    "Every compare- step in turn, stopping at the first that fails.";

pub(crate) const MSG_RECORD_WINDOW: &str =
    "The record of the window, made of the code in the folder it runs in (the shell's, or the one -C names): in \
descriptions/, each window test's descriptions, lights and engine requests in order, one file a test; in pictures/, \
the picture of each look the tours stop at, once a tour, one folder a tour; never committed. It goes into the main \
checkout's scratch/records/, in a folder it names itself: main_COMMIT for a commit of main, branch_COMMIT for one that \
main does not have, and branch_COMMIT_changed where files have changes that are not committed. Once it is whole, it \
replaces the last record of main or of the branch, whichever it is of, which is deleted with every record of another \
name and what a record that failed or was stopped left; where it fails, the last ones stay. Nothing but a record is \
deleted.";
pub(crate) const MSG_RECORD_MAIN: &str =
    "The record of the window of main's newest commit, made once a commit; where main is now the commit that the branch's \
record was made of, that record becomes main's and none is made. Else it is made in the main checkout, and refused \
where code, a set or a makefile there has changes that are not committed; a changed document does not matter.";
pub(crate) const MSG_RECORD_WINDOW_FOR_ARGUMENTS: &str = "PROGRAM [ARGUMENT ...]";
pub(crate) const MSG_RECORD_WINDOW_FOR: &str =
    "Makes a record of the window for one program, as record-window does, runs the program with the record's folder after \
its arguments, and deletes the record; the records of main and of the branch stay.";
pub(crate) const MSG_COMPARE_WINDOW_RECORDS: &str =
    "What differs between the records of main and of the branch: each test whose descriptions or engine requests \
differ, and one whose lights alone do, since they follow playback in real time; how many tests are left out because \
they differ only in when a picture of a sound's part arrived; each value that differs, by its path, with how many tests \
differ there and the first of them; and each look's picture, by its colors but for the web engine's own rounding of \
them, with where on it. Two records of one commit differ in the few pictures of something playing. It fails only where \
descriptions or requests differ, or one of the two is missing.";
pub(crate) const MSG_RECORD_FAILED: &str = "the tests failed: {file}";
pub(crate) const MSG_RECORD_EMPTY: &str = "no record of the window: {file}";
pub(crate) const ERR_NO_RECORD_OF_MAIN: &str =
    "main has no record of the window: run make -f Makefile.dev record-main";
pub(crate) const ERR_NO_RECORD_OF_BRANCH: &str =
    "the branch has no record of the window: run make -f Makefile.dev record-window";
pub(crate) const ERR_MAIN_CHANGED: &str =
    "main is not recorded: {path} is not at main's newest commit, or code, a set or a makefile there has changes that \
are not committed";
pub(crate) const MSG_RECORDED: &str = "recorded: {count} tests, {total} pictures";
pub(crate) const MSG_RECORD_IS_IN: &str = "the record is in {path}";
pub(crate) const MSG_RECORDS_COMPARED: &str = "{before} compared with {after}";
pub(crate) const MSG_RECORD_DESCRIPTIONS_DIFFER: &str = "descriptions differ: {name}";
pub(crate) const MSG_RECORD_LIGHTS_DIFFER: &str = "lights alone differ: {name}";
pub(crate) const MSG_RECORD_ONLY_BEFORE: &str = "only before: {name}";
pub(crate) const MSG_RECORD_ONLY_AFTER: &str = "only after: {name}";
pub(crate) const MSG_RECORD_PICTURE_TIMES: &str =
    "left out, differing only in when a picture of a sound's part arrived: {count} tests";
pub(crate) const MSG_RECORD_PLACES: &str =
    "where descriptions and requests differ, each with its tests and the first of them:";
pub(crate) const MSG_RECORD_PLACE: &str =
    "{count}  {path}  {name}\n      before {before}\n      after  {after}";
pub(crate) const MSG_RECORD_PICTURE_DIFFERS: &str = "picture differs: {name}: {text}";
pub(crate) const MSG_PICTURE_ONLY_BEFORE: &str = "only before";
pub(crate) const MSG_PICTURE_ONLY_AFTER: &str = "only after";
pub(crate) const MSG_PICTURE_OF_ANOTHER_SIZE: &str = "another size";
pub(crate) const MSG_PICTURE_PIXELS: &str =
    "{count} pixels, from {left} to {last} across and {start} to {end} down, by {most} at most";
pub(crate) const MSG_RECORD_SIZES: &str = "descriptions: {count} tests; pictures: {total}";
pub(crate) const MSG_RECORD_DESCRIPTIONS_SAME: &str = "descriptions identical";

pub(crate) const MSG_TIME_TEST_ARGUMENTS: &str = "PROGRAM [ARGUMENT ...]";
pub(crate) const MSG_TIME_TEST: &str =
    "Runs a test program, its output and its exit code its own, and records the seconds the test took in the main \
checkout's scratch/test_times/, as the check does for each test; given --list, it records nothing.";
pub(crate) const MSG_SHOW_TIMES_ARGUMENTS: &str = "[DAYS]";
pub(crate) const MSG_SHOW_TIMES: &str =
    "The times of the last DAYS days recorded, or of the last one: each step over one second by the clock (a build, a \
record of the window, a comparison, a step of the check), then each test over one second of the processor, with its \
least, middle and greatest seconds and their ratio, and each run of the check with the sum of its tests' seconds.";
pub(crate) const MSG_RECORD_STEP_TIME_ARGUMENTS: &str = "STEP FILE";
pub(crate) const MSG_RECORD_STEP_TIME: &str =
    "Records how long a step took beside the tests' times, from the FILE that /usr/bin/time -p -o FILE wrote, and \
removes the file; make -f Makefile.dev runs it after each build, record of the window and comparison of two records.";
/// The head of a table of times, and a row of it, its numbers of the processor and by the clock.
pub(crate) const MSG_TIMES_COLUMNS: &str = "\
processor seconds                     clock seconds
   least   middle  greatest   ratio      least   middle  greatest   ratio   {kind}";
pub(crate) const MSG_TIMES: &str = "\
{:8.2f} {:8.2f}  {:8.2f}  {:6.1f}   {:8.2f} {:8.2f}  {:8.2f}  {:6.1f}   {name}";
pub(crate) const MSG_RUN_TIMES: &str =
    "{name}: tests {:.0f}, processor seconds {:.1f}, clock seconds {:.1f}";
pub(crate) const ERR_NOT_TEST_TIMES: &str = "not a test's times: ";
pub(crate) const ERR_NO_TEST_TIMES: &str = "no test times are recorded";
pub(crate) const ERR_NOT_DAYS: &str = "not a number of days: ";

pub(crate) const MSG_DRAW_MOCKUP_PICTURE_ARGUMENTS: &str = "FILE.svg";
pub(crate) const MSG_DRAW_MOCKUP_PICTURE: &str =
    "A mockup as a picture beside it, FILE.png, two pixels to a point, in the fonts of the window's page, drawn with \
no window; run in a copy of the repository whose page's packages and browser make -f Makefile.dev check has fetched.";

pub(crate) const MSG_COMPARE_TEST_TIMES_ARGUMENTS: &str = "TEST ...";
pub(crate) const MSG_COMPARE_TEST_TIMES: &str =
    "The processor seconds of each test whose name contains a TEST, before the change in the folder it runs in and \
since: the middle of the last five times the check recorded before main came to the commit the change starts from, the \
middle of the last five since, and how many times the first the second is. make -f Makefile.dev check TESTS='TEST' \
records a run.";
/// The head of the comparison of tests' times, a test's row, and a test that has times on one side alone.
pub(crate) const MSG_COMPARED_TIMES_COLUMNS: &str = "\
processor seconds
  before    after   ratio   runs           test";
pub(crate) const MSG_COMPARED_TIMES: &str =
    "{:8.2f} {:8.2f}  {:6.1f}   {:.0f} and {:.0f} runs   {name}";
pub(crate) const MSG_TIMED_BEFORE: &str = "only before the change: {name}";
pub(crate) const MSG_TIMED_AFTER: &str = "only since the change: {name}";
pub(crate) const ERR_NO_MOVE_OF_MAIN: &str = "git has no record of when main came to this commit";

pub(crate) const MSG_RUN_ARGUMENTS: &str = "STAGE|STEP [--without-landing]";
pub(crate) const MSG_RUN: &str =
    "Runs a stage of development/test_plan.yml: commit, the check; land, a landing on main, or with \
--without-landing its steps alone; push, on main; or one of the steps it lists as run by hand, by its name. The words \
of the variable TESTS add to the check the tests whose names contain one of them; TESTS=all runs every test.";
pub(crate) const MSG_EXPLAIN_ARGUMENTS: &str = "STAGE";
pub(crate) const MSG_EXPLAIN: &str =
    "Says of each step of a stage of development/test_plan.yml which command it runs for the files changed now, or \
why it is left out, and starts none.";
pub(crate) const MSG_PASSED: &str =
    "Says, by its exit code, whether a check passed on the files it reads as they are now, as the commit script asks.";
pub(crate) const MSG_CHECK_STYLE: &str =
    "Every check of the code's style that the commit check runs, over the whole program, side by side on the \
computer's cores; each that fails is named above its findings.";
pub(crate) const MSG_CHECK_TEST_NAMES: &str =
    "Each test, each word of tests' names and each file or folder that development/test_plan.yml names is there, each \
test marked #[ignore] is listed there as run by hand, and each word of the variable TESTS is in a test's name, by the \
list of tests that cargo-nextest prints as JSON, read from the standard input.";
/// What a run of the test plan says of itself and of a step, after the step's name.
pub(crate) const MSG_PLAN_DIFFERS: &str = "the test plan differs from main: ";
pub(crate) const MSG_RUNS: &str = ": runs: ";
pub(crate) const MSG_LEFT_OUT: &str = ": left out: ";
pub(crate) const MSG_PASSED_BEFORE: &str = "passed on the same files: ";
pub(crate) const MSG_NO_TEST_NEEDED: &str = "no test uses what changed";
/// What a run says of the tests that it did not run again, after how many they are.
pub(crate) const MSG_TESTS_PASSED_BEFORE: &str = " tests passed on the same files before";
pub(crate) const MSG_CHECK_TIMES: &str = "check times: ";
pub(crate) const MSG_STEP_FAILED: &str = " failed: ";
pub(crate) const MSG_STEP_EXIT_CODE: &str = "its exit code is ";
pub(crate) const MSG_STEP_OVER_LIMIT: &str = "over its limit of ";
pub(crate) const MSG_STEP_NOT_JUDGED: &str = ": not judged, the computer was busy";
pub(crate) const MSG_STEP_COMPILED: &str = "it compiled what the build should have: ";
pub(crate) const MSG_STEP_TEST_NOT_PASSED: &str = "it does not say that this test passed: ";
pub(crate) const MSG_STEP_NOT_RUN: &str = "it was not run, as one of these did not pass: ";
/// What is wrong with a test, a word of tests' names or a file the plan names, and with a test it does not.
pub(crate) const MSG_TEST_UNKNOWN: &str = "no test has this name: ";
pub(crate) const MSG_WORD_UNKNOWN: &str = "no test's name contains this: ";
pub(crate) const MSG_CODE_MISSING: &str =
    "tests are named for a file or folder that is not there: ";
pub(crate) const MSG_TEST_NOT_IGNORED: &str =
    "listed as run by hand, but no test marked #[ignore]: ";
pub(crate) const MSG_TEST_IGNORED: &str = "marked #[ignore], but not listed as run by hand: ";
/// What is wrong with the plan's file, after the place in it.
pub(crate) const ERR_PLAN_KEY: &str = "no such key";
pub(crate) const ERR_PLAN_VALUE: &str = "not a value it may have";
pub(crate) const ERR_PLAN_MISSING: &str = "it must be given";
pub(crate) const ERR_PLAN_NAME: &str = "no stage or step has this name: ";
pub(crate) const ERR_PLAN_NOT_LIST: &str = "not a list of texts";
pub(crate) const ERR_PLAN_NOT_MAP: &str = "not a mapping";
/// What is said of a path or a crate that the plan says is read, before its name, where there is none.
pub(crate) const ERR_NO_CHECKED_FILE: &str = "no checked file is at or under ";
pub(crate) const ERR_NO_SUCH_CRATE: &str = "the workspace has no crate of this name: ";
/// Why a run did not start or pass.
pub(crate) const ERR_NO_SUCH_STAGE: &str = "no such stage or step run by hand; there are: ";
pub(crate) const ERR_CHECKED_FILE_CHANGED: &str =
    "a checked file changed while the check ran: run it again";
pub(crate) const ERR_PROGRAM_FAILED: &str = " failed";
/// What a landing says of the lock, before the name of the landing that has it, and why it stops.
pub(crate) const MSG_LAND_LOCK_TAKEN_OVER: &str =
    "land: a landing was killed, and its lock is taken over: ";
pub(crate) const ERR_LAND_LOCKED: &str = "land: a landing runs already; land once it has ended: ";
pub(crate) const ERR_LAND_ON_MAIN: &str = "land: run on the branch to land, not on main";
pub(crate) const ERR_LAND_NOT_COMMITTED: &str =
    "land: commit the code first: a landing checks what the branch has committed";
pub(crate) const ERR_LAND_NO_MAIN: &str = "land: main is checked out in no folder";
pub(crate) const ERR_LAND_CONFLICT: &str =
    "land: the rebase onto main meets a conflict: resolve it by hand, then land again";
pub(crate) const ERR_LAND_MAIN_MOVED: &str =
    "land: main moved during the check, so what was checked is not what would land: land again";

pub(crate) const MSG_COMPARE_RECORDED: &str =
    "{count} sets had llamatron's answers recorded as approved";
pub(crate) const MSG_COMPARE_NOT_HELD: &str = "{path}: not held: {text}";
pub(crate) const MSG_COMPARE_DIFFERS: &str = "{path}: {text}";
pub(crate) const MSG_COMPARE_COUNT: &str = "{count} of {total} sets differ";
pub(crate) const MSG_COMPARE_COUNT_SKIPPING: &str =
    "{count} of {total} sets differ, {number} skipped as the step does not apply";
pub(crate) const MSG_NO_ANSWER_RECORDED: &str = "no answer recorded";
pub(crate) const MSG_STEP_NO_LONGER_APPLIES: &str =
    "an answer is recorded, but the step does not apply to it";
pub(crate) const MSG_COMPARE_NOTHING: &str = "nothing was compared";
pub(crate) const MSG_STEP_PANICKED: &str = "{path}: the step panicked";
pub(crate) const MSG_DIFFERS_FROM_CHECKSUM: &str =
    "differs from the checksum of the approved answer";
pub(crate) const MSG_LENGTHS_DIFFER: &str = "lengths {first} and {other}";
pub(crate) const MSG_FIRST_DIFFERENCE: &str = "at {place}: held {first!r}, made {other!r}";
pub(crate) const ERR_ANSWERS_NOT_RECORDED: &str = "the answers could not be recorded: {problem}";

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the helper prints for a person: its usage, each subcommand's arguments and what it does, and its refusals.

pub(crate) const MSG_USAGE: &str =
    "usage: llamatron-helper [-C FOLDER] SUBCOMMAND [ARGUMENTS], or SUBCOMMAND --help for one; \
with -C, it works in FOLDER as if started there, as git -C does, the shell's folder where none is named";
pub(crate) const MSG_SUBCOMMAND_LINE: &str = "  {name} {arguments}\n      {description}";
pub(crate) const MSG_SUBCOMMAND_HELP: &str =
    "usage: llamatron-helper [-C FOLDER] {name} {arguments}\n\n{description}";
pub(crate) const MSG_NO_SUCH_SUBCOMMAND: &str = "llamatron-helper: no subcommand called ({name})";
pub(crate) const MSG_NO_FOLDER_NAMED: &str = "llamatron-helper: {name} names no folder";
pub(crate) const MSG_FOLDER_NOT_ENTERED: &str = "llamatron-helper: cannot work in ({file}): {text}";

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
dead-code, which writes the indexes.";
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
    "the built program is older than the code: run sh build.sh first";
pub(crate) const MSG_INLINE_WRITES: &str =
    "an inline script writes files: to change a file, use the \
editing tool; a script in scratch/scripts/ may only read or measure";
pub(crate) const MSG_GIT_ADD: &str =
    "git add stages files outside a rebase stopped mid-way: name each file to the commit script, which stages it";
pub(crate) const MSG_COMMIT_FORM: &str = "a commit is a call that starts with \
development/scripts/commit.sh, or with git commit -F - -- for rule files alone, the path of each file typed out after \
it with no $(...), variable or *, its message in a heredoc and nothing joined to it";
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

pub(crate) const MSG_FOLDER_OUTSIDE_LANES: &str = "cd moves out of every open lane's worktree while a lane is \
open: the coordinator does not change the session's folder while a run is being worked on, and names paths outside \
it in full instead";
pub(crate) const MSG_LANE_NOT_OPEN: &str =
    "{name} is not open for work on code, so its run hands back to the coordinator";

pub(crate) const MSG_LANE_ARGUMENTS: &str = "LANE";
pub(crate) const MSG_OPEN_LANE_HELP: &str = "Opens a work lane for work on code, named as its folder in \
scratch/worktrees/, making its worktree there (branch LANE, from main, or the branch LANE where it is there \
already) where it has none; refuses it where three are open, naming them. The open lanes are recorded in the main checkout's \
scratch/open_lanes/.";
pub(crate) const MSG_CLOSE_LANE_HELP: &str =
    "Closes a work lane, whose builds, tests, checks, comparisons and \
landings the hook before every shell command then refuses.";
pub(crate) const MSG_LANE_OPEN: &str = "{name} is open; open lanes: {names}";
pub(crate) const MSG_LANE_CLOSED: &str = "{name} is closed; open lanes: {names}";
pub(crate) const MSG_NO_LANES: &str = "none";
pub(crate) const MSG_TOO_MANY_LANES: &str =
    "{name} is not opened: at most {count} lanes are open, and {names} are; close one first";
pub(crate) const MSG_LANE_NOT_A_NAME: &str =
    "{name} is not opened: a lane is named as one folder in scratch/worktrees/";
pub(crate) const MSG_LANE_UNMADE: &str =
    "{name} is not opened: its worktree in scratch/worktrees/ is not made: {error}";
pub(crate) const MSG_WORKTREE_OUTSIDE: &str = "git worktree puts a worktree in {path}, outside \
scratch/worktrees/: make a lane's worktree with llamatron-helper open-lane LANE";

pub(crate) const MSG_GENERATE_BOOT_ART_ARGUMENTS: &str = "[FOLDER]";
pub(crate) const MSG_GENERATE_BOOT_ART: &str =
    "The window's boot's art: the circuit board it shows under its \
glass, drawn from a fixed seed as board.jpg, all that never changes, and over it board_live.svg, \
the lights, the red display and the printed words; written to src/ux/tauri/web/art or the folder named.";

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
    "Every compare- step in turn, as the push runs them, stopping at the first \
that fails.";

pub(crate) const MSG_STYLES_ARGUMENTS: &str = "[STYLE ...]";
pub(crate) const MSG_STYLE_ARGUMENT: &str = "STYLE";
pub(crate) const MSG_SHOW_SONG_MEASURES: &str =
    "What sixty songs of the song wizard come to, of each style named \
or of every style: each measure's number beside the number to reach.";
pub(crate) const MSG_SHOW_MEASURE_LIST: &str =
    "Every measure of the song wizard's songs, by subject: what it \
counts, in one sentence, and the number to reach.";
pub(crate) const MSG_RECORD_SONGS: &str =
    "The notes of sixty songs of a style as they are now, written to \
development/comparisons/wizard_songs/ for show-song-changes.";
pub(crate) const MSG_SHOW_SONG_LEVELS_ARGUMENTS: &str = "SONGS [STYLE ...]";
pub(crate) const MSG_SHOW_SONG_LEVELS: &str = "plays that many songs of each style of the song wizard named, or of every style, offline and shows how loud their sections, players and drums are as heard";
pub(crate) const MSG_GENERATE_SONG_WAV_ARGUMENTS: &str = "STYLE SEED FILE";
pub(crate) const MSG_GENERATE_SONG_WAV: &str =
    "writes a WAV file of the song a style of the song wizard makes from a seed";
pub(crate) const MSG_SHOW_SET_LEVELS_ARGUMENTS: &str = "SET ...";
pub(crate) const MSG_SHOW_SET_LEVELS: &str = "plays each set's current song offline and shows how far every drum's hits stand over the rest of the band, a line a drum and scene, and the low end of the band and of each player, its columns parted by tabs";
pub(crate) const MSG_SHOW_SONG_CHANGES: &str =
    "What changed in a style's sixty songs since record-songs: how many \
changed, in which tracks and sections and by how many notes, and how the songs grow now. It fails on no change.";
pub(crate) const MSG_RECORD_WINDOW_ARGUMENTS: &str = "FOLDER";
pub(crate) const MSG_RECORD_WINDOW: &str =
    "The record of the window, made of the code in the folder it runs in (the shell's, or the one -C names), into the \
folder named, made anew: in descriptions/, each window test's descriptions, lights and engine requests in order, one \
file a test; in pictures/, the picture of each look the tours stop at, once a tour, one folder \
a tour; never committed.";
pub(crate) const MSG_COMPARE_RECORDS_ARGUMENTS: &str = "BEFORE AFTER";
pub(crate) const MSG_COMPARE_RECORDS: &str =
    "Two records of record-window held to each other: each test's descriptions and \
engine requests byte for byte, its lights apart, since they follow playback in real time; each look's picture by its \
colors, but for the web engine's own rounding of them, listed where it differs, as two records of one commit differ in \
the few pictures of something playing. It fails only where descriptions differ.";
pub(crate) const MSG_RECORD_FAILED: &str = "the tests failed: {file}";
pub(crate) const MSG_RECORD_EMPTY: &str = "no record of the window: {file}";
pub(crate) const MSG_RECORDED: &str = "recorded: {count} tests, {total} pictures";
pub(crate) const MSG_RECORD_DESCRIPTIONS_DIFFER: &str = "descriptions differ: {name}";
pub(crate) const MSG_RECORD_LIGHTS_DIFFER: &str = "lights alone differ: {name}";
pub(crate) const MSG_RECORD_ONLY_BEFORE: &str = "only before: {name}";
pub(crate) const MSG_RECORD_ONLY_AFTER: &str = "only after: {name}";
pub(crate) const MSG_RECORD_PICTURE_DIFFERS: &str = "picture differs: {name}";
pub(crate) const MSG_RECORD_SIZES: &str = "descriptions: {count} tests; pictures: {total}";
pub(crate) const MSG_RECORD_DESCRIPTIONS_SAME: &str = "descriptions identical";

pub(crate) const MSG_TIME_TEST_ARGUMENTS: &str = "PROGRAM [ARGUMENT ...]";
pub(crate) const MSG_TIME_TEST: &str =
    "Runs a test program, its output and its exit code given back as they are, and adds a line to the day's file in the \
main checkout's scratch/test_times/ with the seconds the test took, by the clock and of the processor. The commit \
check runs each test through it. A program asked for the list of its tests is run and nothing is recorded.";
pub(crate) const MSG_SHOW_TIMES_ARGUMENTS: &str = "[DAYS]";
pub(crate) const MSG_SHOW_TIMES: &str =
    "The test times recorded on the last DAYS days that have any, or on the last one: each test over one second of the \
processor with its least, middle and greatest seconds, of the processor and by the clock, and how many times the least \
the greatest is; then each run of the commit check with its cores and the sum of its tests' seconds.";
/// The table of the tests' times: the head over its columns, and a test's row, its first four numbers of the
/// processor and the next four by the clock.
pub(crate) const MSG_TEST_TIMES_COLUMNS: &str = "\
processor seconds                     clock seconds
   least   middle  greatest   ratio      least   middle  greatest   ratio   test";
pub(crate) const MSG_TEST_TIMES: &str = "\
{:8.2f} {:8.2f}  {:8.2f}  {:6.1f}   {:8.2f} {:8.2f}  {:8.2f}  {:6.1f}   {name} {text}";
pub(crate) const MSG_RUN_TIMES: &str =
    "{start}, {name}, {count} cores: tests {total}, processor seconds {seconds:.1f}, \
clock seconds {clock:.1f}";
pub(crate) const ERR_TIME_TEST_ARGUMENTS: &str = "time-test takes a test program and its arguments";
pub(crate) const ERR_SHOW_TIMES_ARGUMENTS: &str =
    "show-times takes a number of days, 1 or more, or nothing";
pub(crate) const ERR_TEST_TIMES_VARIABLE: &str =
    "time-test needs {name}, which development/scripts/check_before_commit.sh sets";
pub(crate) const ERR_TEST_TIMES_FILE: &str = "{file}: {problem}";
pub(crate) const ERR_TEST_TIMES_UNMEASURED: &str = "{file} did not contain the test's times";
pub(crate) const ERR_TEST_TIMES_LINE: &str = "{file}, line {number} is no record of a test's times";
pub(crate) const ERR_NO_TEST_TIMES: &str = "no test times are recorded in {file}";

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

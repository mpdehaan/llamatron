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
pub(crate) const MSG_CHECK_TRIAL: &str = "No file of a trial that starts another program, before make -f Makefile.dev \
run-trial compiles it: its Rust, its manifest and its files for the window's page; and cargo asked only to build, \
check, run or test it.";
pub(crate) const MSG_CHECK_TRIAL_ARGUMENTS: &str = "FOLDER [CARGO'S ARGUMENTS]";
pub(crate) const MSG_CHECK_TYPE_NAMES: &str =
    "No two structs, enums or traits sharing a name, test code included; the \
files named, or else every Rust file of src/ and development/.";
pub(crate) const MSG_CHECK_UNUSED_ITEMS: &str =
    "Every public item that nothing names; the files named, or else every \
Rust file.";
pub(crate) const MSG_CHECK_WINDOW_TESTS: &str =
    "Each place of the window's tests and walks that reads inside the \
window, writes a place by hand, names an arrow key, sends an input that the test built or presses keys without the \
tests' reader, then the number of tests, of assertions and of such places in each file; the files named, or else all of them.";
pub(crate) const MSG_COUNT_CODE_LINES_ARGUMENTS: &str = "BEFORE AFTER";
pub(crate) const MSG_COUNT_CODE_LINES: &str =
    "The lines of code of each crate at two commits and how far they moved, program and tests apart, and of all crates \
together: Rust, TypeScript and style sheets, without blank lines, comments and generated files.";
pub(crate) const MSG_SORT_RUST_IMPORTS_ARGUMENTS: &str = "FILE ...";
pub(crate) const MSG_SORT_RUST_IMPORTS: &str =
    "Puts the imports of the files named in the order check-import-groups asks for, the names of one module in one \
line, and writes each file as rustfmt does; prints each file it changes.";
pub(crate) const MSG_CHECK_SHELL_COMMAND: &str =
    "Claude Code's hook before every shell command and every write of an editing tool. A command, and each command that \
it, a script of scratch/scripts/ or another program starts, runs only a program of the one table \
(development/helper/src/constants/allowed_programs.rs), for the uses that the table allows. It refuses also a commit \
in another form than its two, a build, the check or a push followed by ; or ||, the check piped, a build, a test, a \
check, a comparison or a landing started from the worktree of a lane that is not open, a cd out of the open lane's \
worktree, git worktree and git branch where they change one, echo, printf or a heredoc writing into a file, a write \
into the repository from the shell, an edit in place of its files, and a new folder or file directly in scratch/ that \
development/made_paths.tsv does not list. It reads the command as JSON on standard input.";
/// Why the hook refuses each kind of command.
pub(crate) const MSG_FOLLOWED: &str =
    "what follows '{name}' hides whether it failed: join the next command with \
&&, which runs it only where this one passed, and send the check's output into no pipe";
pub(crate) const MSG_WRITES_INTO: &str =
    "it writes {file} in the repository from the shell: edit it with the editing tool";
pub(crate) const MSG_EDITS_IN_PLACE: &str =
    "it edits a file of the repository in place: edit it with the editing tool";
pub(crate) const MSG_CHECK_STALE_BUILD: &str = "Claude Code's hook when a turn would end: keeps \
the turn going, once, while the program is older than the code; reads Claude Code's JSON on standard input.";
/// Why the end-of-turn hook keeps the turn going.
pub(crate) const MSG_BUILD_OLDER: &str =
    "the built program is older than the code: run make build first";
pub(crate) const MSG_NOT_ALLOWED: &str = "{name} is not in the table of the programs that may run, \
ALLOWED_PROGRAMS in development/helper/src/constants/allowed_programs.rs: use one that is, or ask the user whether \
{name} joins them, saying what it is for";
pub(crate) const MSG_NOT_WRITTEN_OUT: &str = "the program that this starts, or what it is told to do, is not written \
out: a variable, the output of another command or a value of the script is in its place. Write the command out, its \
program and its subcommand as text";
pub(crate) const MSG_SCRIPT_NOT_READ: &str =
    "{path} is not there to be read, so what it starts cannot be judged: save it first, and run it in a call of its own";
pub(crate) const MSG_BUILT_PROGRAM: &str =
    "{name} is a built program, which make alone starts: make -f Makefile.dev \
check-changes runs the tests that what you changed needs, make -f Makefile.dev run-trial TRIAL=FOLDER ARGUMENTS='run --release' a trial, and \
make -f Makefile.dev lists the other targets";
pub(crate) const MSG_SCRIPT_BY_PATH: &str = "{name} is run by its path, so that its own first line names what runs it: \
write bash scratch/scripts/NAME.sh or python3 scratch/scripts/NAME.py; a script of development/scripts/ is run by its \
target, which make -f Makefile.dev lists";
pub(crate) const MSG_MAKE_FORM: &str =
    "make runs only the targets of Makefile and Makefile.dev, from the top folder \
of a copy of the repository: make -f Makefile.dev TARGET, with -C FOLDER for another copy";
pub(crate) const MSG_MAKE_VARIABLE: &str = "{name}= is no variable that a target takes, or its value has a mark that \
the target's shell would read as a command: make -f Makefile.dev lists the targets and their variables, and \
make -f Makefile.dev check-changes finds out by itself which tests to run";
pub(crate) const MSG_SET_FOR_MAKE: &str =
    "{name} is set for make, which would change what the target runs: run make in \
a call of its own, with no variable of the shell set for it";
pub(crate) const MSG_HELPER_CHANGES: &str =
    "llamatron-helper {name} does more than read, so make runs it: \
make -f Makefile.dev lists the targets";
pub(crate) const MSG_OUTSIDE_PLACES: &str =
    "{name} changes {path}, which is not in the repository, the designs folder \
or a folder of /private/tmp whose name starts with claude: use a path in one of them, such as scratch/run/";
pub(crate) const MSG_KILL_FORM: &str =
    "kill stops a process by its id: kill ID, for one that you started; kill -0 ID \
says whether it runs";
pub(crate) const MSG_FIND_CHANGES: &str =
    "find only finds and prints here: remove a file with rm on its exact path, \
and write a list with > scratch/run/NAME";
pub(crate) const MSG_SORT_WRITES: &str =
    "sort only prints here: write what it prints with > scratch/run/NAME";
pub(crate) const MSG_PREPROCESSOR: &str =
    "rg only searches here, and this option starts another program: write that \
program before a pipe to rg";
pub(crate) const MSG_SPLIT_ENVIRONMENT: &str =
    "env -S reads a command from one text: write its words out after env";
pub(crate) const MSG_PICTURE_CHANGED: &str =
    "sips only reads a picture here: sips -g pixelWidth -g pixelHeight FILE";
pub(crate) const MSG_AWK_RUNS: &str =
    "awk only reads and prints here, and this program starts a command with system() \
or |: write that command in a pipe before or after awk";
pub(crate) const MSG_OTHER_LANGUAGE: &str = "{name} runs a language that no script is written in: print with sed or \
awk, change a file with the editing tool, and write a script for the shell or python3 in scratch/scripts/";
pub(crate) const MSG_OPENS_WINDOW: &str =
    "{name} opens a window or plays a sound on the user's computer: give the \
user the command to run";
pub(crate) const MSG_PAGE_TOOL: &str = "{name} is run by the target of one named task on the window's page: make -f \
Makefile.dev check-page-types, check-page-lint, check-page-layout, format-page or build-test-page; a trial that drives \
the page is a crate, which run-trial runs";
pub(crate) const MSG_CARGO_CHECK: &str =
    "cargo check would compile everything a second time, beside the check's own \
build: run make -f Makefile.dev check-compiles";
pub(crate) const MSG_CARGO_TREE: &str =
    "cargo's list of libraries has a target of its own: make -f Makefile.dev \
show-library-users LIBRARY=NAME, which crates use a library";
pub(crate) const MSG_GIT_ADD: &str =
    "git add stages files outside a rebase stopped mid-way: make -f Makefile.dev commit stages the files in FILES=";
pub(crate) const MSG_GIT_UNCHECKED: &str =
    "this command of git makes or moves commits that no check has passed: make -f Makefile.dev commit commits, and \
make -f Makefile.dev land merges, on the user's yes";
pub(crate) const MSG_COMMIT_FORM: &str = "a commit is make -f Makefile.dev commit FILES='FILE ...', or git commit -F \
- -- FILE ... for CLAUDE.md and the rule files in .claude/ alone, the path of each file typed out with no $(...), \
variable or *, its message in a heredoc and nothing joined to it";
pub(crate) const MSG_GIT_STASH: &str =
    "git stash puts work where every worktree sees it: commit it on the lane's \
branch with make -f Makefile.dev commit";
pub(crate) const MSG_GIT_UNDO: &str =
    "git checkout and git restore undo an edit: change the file back with the \
editing tool; git switch changes the branch";
pub(crate) const MSG_CARGO: &str =
    "cargo would build everything a second time, beside the check's own build: run \
make -f Makefile.dev check-changes, or make build; and for a crate of scratch/trials/ or \
scratch/throwaway/ make -f Makefile.dev run-trial TRIAL=FOLDER ARGUMENTS='run --release'";
pub(crate) const MSG_CARGO_FORMAT: &str =
    "cargo fmt and rustfmt write files that are not yours: run make -f Makefile.dev \
sort-rust-imports ARGUMENTS='FILE ...', which writes each of them as rustfmt does";
pub(crate) const MSG_GIT_PUSH: &str =
    "git push is never typed: a push is one of two targets, each run only when the \
user asks for it: make -f Makefile.dev push for this repository, make -f Makefile.dev push-designs for the designs folder";
pub(crate) const MSG_GIT_RM: &str =
    "git rm stages a removal: remove the file with rm on its exact path";
pub(crate) const MSG_GIT_RESET: &str =
    "git reset changes what is staged or undoes work: make -f Makefile.dev commit stages the files in FILES=";
pub(crate) const MSG_PYTHON_INLINE: &str =
    "python3 -c runs an inline script: to change a file, use the \
editing tool; a script in scratch/scripts/ may only read or measure";
pub(crate) const MSG_UNSAVED_SCRIPT: &str = "{name} runs only a script saved in scratch/scripts/, a shell's ending in \
.sh and Python's in .py, never one from standard input: to change a file, use the editing tool; a script in \
scratch/scripts/ may only read or measure; a script of development/scripts/ is run by its target, which make -f \
Makefile.dev lists";
pub(crate) const MSG_PGREP: &str =
    "{name} finds a process by its name, which may be another's: wait for a background job \
by its completion notice, or by its process id with kill -0; ps lists what runs";
pub(crate) const MSG_PRINTED_INTO: &str =
    "echo, printf or a heredoc writes {file}: write a file with the editing tool";

pub(crate) const MSG_FOLDER_OUTSIDE_LANE: &str = "cd moves out of the open lane's worktree: the coordinator \
does not change the session's folder while a run is being worked on, and names paths outside it in full instead";
pub(crate) const MSG_LANE_NOT_OPEN: &str =
    "{name} is not open for work on code, so its run hands back to the coordinator";

pub(crate) const MSG_LANE_ARGUMENTS: &str = "LANE";
pub(crate) const MSG_OPEN_LANE_HELP: &str = "Opens the one work lane, scratch/worktrees/lane, for the next work on \
code, making its worktree (branch lane, from main, or the branch lane where it is there already) where it has none, and \
moving a branch with no work of its own forward to main. It refuses every other name, and refuses while the lane that is \
open has files not committed or commits that main has not.";
pub(crate) const MSG_CLOSE_LANE_HELP: &str =
    "Closes a work lane, whose builds, tests, checks, comparisons and \
landings the hook before every shell command then refuses.";
pub(crate) const MSG_LANE_OPEN: &str = "{name} is open";
pub(crate) const MSG_LANE_CLOSED: &str = "{name} is closed";
pub(crate) const MSG_LANE_UNMERGED: &str =
    "{name} is not opened: the open lane {other} has {count} commit(s) that main has \
not and {more} file(s) not committed, which make -f Makefile.dev show-lane lists";
pub(crate) const MSG_SHOW_LANE: &str = "Says the state of the open lane and of the main checkout, as a landing would \
judge them: the commits that main has not, the files not committed, whether the whole check has passed on them, how much \
the builds take, what runs, and how often the check and its tests ran since the last merge; and in its last line what \
may be done now. It changes nothing.";
pub(crate) const MSG_NO_LANE_OPEN: &str =
    "no lane is open: make -f Makefile.dev open-lane ARGUMENTS=lane opens one";
pub(crate) const MSG_OPEN_LANE_IS: &str = "open lane: {path}, on the branch {name}";
pub(crate) const MSG_BRANCH_HAS_MAIN: &str = "the branch has every commit of main";
pub(crate) const MSG_MAIN_MOVED: &str = "main has {count} commit(s) that the branch has not";
pub(crate) const MSG_ABOVE_MAIN: &str = "commits that main has not: {count}";
pub(crate) const MSG_LANE_FILES: &str = "files of the lane not committed: {count}";
pub(crate) const MSG_CHECK_NOT_PASSED: &str = "the whole check has not passed on these files";
pub(crate) const MSG_PROGRAM_IS_NEW: &str =
    "the program in the main checkout is as new as its code";
pub(crate) const MSG_PROGRAM_OLDER: &str =
    "the program in the main checkout is older than its code, such as {file}";
pub(crate) const MSG_MAIN_FILES: &str = "files of the main checkout not committed: {count}";
pub(crate) const MSG_MADE_FILES_SIZE: &str = "what builds and tools made takes ";
pub(crate) const MSG_AT_MOST: &str = " of at most ";
pub(crate) const MSG_LANDING_RUNS: &str = "a landing runs";
pub(crate) const MSG_CHECK_RUNS: &str = "a check runs in the lane";
pub(crate) const MSG_NOTHING_RUNS: &str = "no check and no landing runs";
/// The last line of what show-lane says.
pub(crate) const MSG_NOTHING_TO_MERGE: &str = "nothing to merge: the lane has no commit of its own";
pub(crate) const MSG_LANDING_REBASES: &str =
    "to merge: main has moved, so make -f Makefile.dev land rebases the branch onto \
it and checks it again, and stops at a conflict";
pub(crate) const MSG_CHECK_FIRST: &str =
    "to check: make -f Makefile.dev check has not passed on these files";
pub(crate) const MSG_READY_TO_MERGE: &str = "ready to merge: make -f Makefile.dev land";
pub(crate) const MSG_LANE_UNMADE: &str =
    "{name} is not opened: its worktree in scratch/worktrees/ is not made: {error}";
pub(crate) const MSG_LANE_OTHER_NAME: &str =
    "{name} is not opened: all work is in one lane, scratch/worktrees/lane: open-lane lane";
pub(crate) const MSG_GIT_WORKTREE: &str =
    "git worktree only adds, moves and removes a throwaway worktree here, in \
scratch/throwaway/ of the lane's worktree: make -f Makefile.dev show-lane says the state of the open lane, and make -f \
Makefile.dev open-lane ARGUMENTS=lane makes its worktree";
pub(crate) const MSG_GIT_BRANCH: &str = "git branch only lists branches here: make -f Makefile.dev open-lane \
ARGUMENTS=lane makes the lane's branch or moves it forward to main, and make -f Makefile.dev show-lane says how far it is";
pub(crate) const MSG_LANE_RECORD: &str =
    "scratch/open_lane is the tool's own record: make -f Makefile.dev show-lane says \
which lane is open, and make -f Makefile.dev open-lane ARGUMENTS=lane opens one";
pub(crate) const MSG_CHECK_RECORD: &str = "scratch/check_passes, scratch/test_times, scratch/check_runs and the \
folders scratch/run/check_steps.* are the check's own record of its runs, which only the check changes: \
make -f Makefile.dev check-changes tests what changed";
pub(crate) const MSG_NOT_LISTED: &str ="{path} would be new in scratch/ and is not in \
development/made_paths.tsv: what is temporary goes in scratch/run/, and what is to last in one of the lasting folders \
that the file names";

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
    "An instrument as JSON, each part with its rows as a track's page shows them and the points of its \
pictures: a preset of a type of the built-in synth, or a track of a set's first song, by its name.";
pub(crate) const ERR_SHOW_PICTURES_ARGUMENTS: &str = "show-pictures takes {arguments}";
pub(crate) const MSG_SHOW_PICTURE_TIMES_ARGUMENTS: &str = "[SET]";
pub(crate) const MSG_SHOW_PICTURE_TIMES: &str = "How many milliseconds each picture of a track's page takes to \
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

pub(crate) const MSG_RECORD_WINDOW_FOR_ARGUMENTS: &str = "PROGRAM [ARGUMENT ...]";
pub(crate) const MSG_RECORD_WINDOW_FOR: &str =
    "Takes the pictures of the walks of the window for one program: runs the walks, then the program with the folder that \
contains pictures/ after its arguments, and deletes the folder; the check's own pictures stay.";
pub(crate) const MSG_PICTURES_TAKEN: &str = "pictures of the tours: ";
pub(crate) const MSG_RECORDS_WAIT: &str =
    "another check reads or deletes records of the window: this one goes on when it is done";
/// What the check says of the window beside main's.
pub(crate) const MSG_WINDOW_SAME: &str = "the window shows the same as main in every test";
pub(crate) const MSG_NO_RECORD_OF_MAIN: &str =
    "the window is compared with nothing: main has no record of it before the next landing";
pub(crate) const MSG_NO_PICTURES_OF_MAIN: &str =
    "the pictures of the window are compared with nothing: main has none before the next landing";
pub(crate) const MSG_RECORD_EMPTY: &str = "a record of the window contains no test's descriptions";
pub(crate) const MSG_RECORD_DESCRIPTIONS_DIFFER: &str = "descriptions differ: {name}";
pub(crate) const MSG_RECORD_ONLY_BEFORE: &str = "only before: {name}";
pub(crate) const MSG_RECORD_ONLY_AFTER: &str = "only after: {name}";
pub(crate) const MSG_RECORD_MOMENTS_DIFFER: &str =
    "tests that show the same at other moments, as where something plays: {count}: {name}";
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
pub(crate) const MSG_RECORD_PICTURES_COMPARED: &str =
    "of {total} pictures, {count} differ from those of main's commit {name}, and {more} of something that moves";

pub(crate) const MSG_TIME_TEST_ARGUMENTS: &str = "PROGRAM [ARGUMENT ...]";
pub(crate) const MSG_TIME_TEST: &str =
    "Runs a test program, its output and its exit code its own, and records the seconds the test took in the main \
checkout's scratch/test_times/, as the check does for each test; given --list, it records nothing.";
pub(crate) const MSG_SHOW_TIMES_ARGUMENTS: &str = "[DAYS]";
pub(crate) const MSG_SHOW_TIMES: &str =
    "The times of the last DAYS days recorded, or of the last one: each step over one second by the clock (a build, a \
comparison, a step of the check), then each test over one second of the processor, with its \
least, middle and greatest seconds and their ratio, and each run of the check with the sum of its tests' seconds.";
pub(crate) const MSG_RECORD_STEP_TIME_ARGUMENTS: &str = "STEP FILE";
pub(crate) const MSG_RECORD_STEP_TIME: &str =
    "Records how long a step took beside the tests' times, from the FILE that /usr/bin/time -p -o FILE wrote, and \
removes the file; make -f Makefile.dev runs it after each build.";
pub(crate) const MSG_PRUNE_BUILDS_ARGUMENTS: &str = "[PROFILE]";
pub(crate) const MSG_PRUNE_BUILDS: &str =
    "Deletes the builds that a newer build of the same thing replaced: of llamatron's own crates in src/target/, and of \
the trials in scratch/cargo/ of the main checkout. Of each crate the newest is left for each name, set of features, \
profile and target. In src/target/ only the PROFILE named, or else every one. A folder that cargo compiles into now is \
left as it is. The check and make build do this after they build.";
/// What is said of the replaced builds, before their number and size, and where there is none.
pub(crate) const MSG_BUILDS_DELETED: &str = "replaced builds deleted: ";
pub(crate) const MSG_NO_BUILD_REPLACED: &str = "no build is replaced";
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

pub(crate) const MSG_RUN_ARGUMENTS: &str = "STAGE|STEP";
pub(crate) const MSG_RUN: &str =
    "Runs a stage of development/test_plan.yml: check_changes, what changed since it last passed can affect; check, \
that and then the rest of the whole check; land, a landing on main; push, on main; or one of the steps it lists as run \
by hand, by its name.";
pub(crate) const MSG_EXPLAIN_ARGUMENTS: &str = "STAGE";
pub(crate) const MSG_EXPLAIN: &str =
    "Says of each step of a stage of development/test_plan.yml which command it runs for the files as they are now, or \
why it is left out, and starts none.";
pub(crate) const MSG_CHECK_COMMIT_ARGUMENTS: &str = "FILE ...";
pub(crate) const MSG_CHECK_COMMIT: &str =
    "Runs check-changes, or on main the whole check, on the files as they are now, for the commit script. It refuses the \
commit where that fails, naming what failed, and where another file that the check reads has changed and is not among \
the FILEs.";
/// Why the commit script commits nothing.
pub(crate) const ERR_NOT_COMMITTED: &str = "commit: not committed: ";
pub(crate) const ERR_ALSO_CHANGED: &str = "also changed and not named: ";
pub(crate) const ERR_CHECK_FAILED: &str = "{name} failed: {other}";
pub(crate) const MSG_CHECK_STYLE: &str =
    "Every check of the code's style that the commit check runs, over the whole program, side by side on the \
computer's cores; each that fails is named above its findings.";
pub(crate) const MSG_CHECK_TEST_NAMES: &str =
    "Each test marked #[ignore], and no other, is listed in development/test_plan.yml as run by hand, by the list of \
tests that cargo-nextest prints as JSON, read from the standard input. In a run of the check it also says how many tests \
run and how many do not, and gives the run the list, by which it knows when every test of a program has passed.";
/// What the list of a stage's steps says of one, after the step's name.
pub(crate) const MSG_RUNS: &str = ": runs: ";
pub(crate) const MSG_LEFT_OUT: &str = ": left out: ";
pub(crate) const MSG_PASSED_BEFORE: &str = "passed on the same files: ";
pub(crate) const MSG_NO_TEST_NEEDED: &str = "every test has passed on the same files";
/// What the check says before it runs its steps.
pub(crate) const MSG_CHECK_WAITS: &str =
    "another check runs in this folder: this one starts when it ends";
pub(crate) const MSG_EVERYTHING_PASSED: &str = "Everything has passed on these files ({time})";
pub(crate) const MSG_CHANGED_SINCE_PASS: &str = "Files changed since check-changes last passed: ";
pub(crate) const MSG_CHANGED_SINCE_MAIN: &str = "Files changed since the branch left main: ";
pub(crate) const MSG_NO_FILE_CHANGED: &str = "none";
pub(crate) const MSG_MORE_FILES: &str = "\n  ... ({count} more)";
pub(crate) const MSG_RUN_STEPS: &str = "Runs: ";
pub(crate) const MSG_ONLY_LINTS: &str = "only the steps that run every time";
pub(crate) const MSG_STEPS_PASSED: &str = "; passed on the same files before: ";
/// How many tests and tours the check runs, before their crates, and how many it does not.
pub(crate) const MSG_TESTS_RUN: &str = "Runs {count} of {total} tests and {number} of {most} tours";
pub(crate) const MSG_TESTS_NOT_RUN: &str =
    "Not run: {count} tests and {number} tours, which passed on files that have not changed.";
/// What show-lane says of the runs of the check since the last merge.
pub(crate) const MSG_CHECK_RUN_COUNTS: &str =
    "Since the last merge: check-changes ran {count}, the whole check {total}, and {number} of these runs failed.";
pub(crate) const MSG_RUNS_UNFINISHED: &str = " {count} did not finish.";
pub(crate) const MSG_TEST_RUN_COUNTS: &str = "Tests ran {count}, {total} different tests.";
pub(crate) const MSG_NONE_REPEATED: &str = " None ran twice on the same files.";
pub(crate) const MSG_REPEATED_TESTS: &str =
    " A test ran again on files that had not changed {count}.";
pub(crate) const MSG_UNRELIABLE_TESTS: &str =
    "Unreliable: failed, then passed with no file changed: ";
/// How often something happened.
pub(crate) const MSG_ONCE: &str = "once";
pub(crate) const MSG_TIMES_OFTEN: &str = "{count} times";
/// What a run says of a step that failed, and how it ended.
pub(crate) const MSG_STEP_FAILED: &str = "FAILED ";
pub(crate) const MSG_STEP_EXIT_CODE: &str = "its exit code is ";
pub(crate) const MSG_STEP_OVER_LIMIT: &str = "over its limit of ";
pub(crate) const MSG_STEP_NOT_JUDGED: &str = ": not judged, the computer was busy";
pub(crate) const MSG_STEP_COMPILED: &str = "it compiled what the build should have: ";
pub(crate) const MSG_STEP_OUTPUT: &str = "all that it printed: ";
pub(crate) const MSG_SLOWEST_STEPS: &str = "slowest: ";
pub(crate) const MSG_STEP_NOT_RUN: &str = "not run: {name}, which needs {other}";
pub(crate) const MSG_RUN_PASSED: &str = "passed in {count} s";
pub(crate) const MSG_RUN_FAILED: &str = "failed after {count} s";
/// What is said of a test that took longer than the plan lets it, and what is wrong with a limit of the plan.
pub(crate) const MSG_TEST_TOOK_CLOCK: &str = "took {count} s, limit {most}: {name}";
pub(crate) const MSG_TEST_TOOK_PROCESSOR: &str =
    "took {count} s of processor time, limit {most}: {name}";
pub(crate) const MSG_LIMIT_OF_NO_TEST: &str = "over_limit names a test that the check has not: ";
pub(crate) const MSG_LIMIT_RAISED: &str = "a time limit goes down, never up: ";
pub(crate) const MSG_LIMIT_ADDED: &str = "no test is added to over_limit, make it faster: ";
/// What is wrong with a test that is run by hand.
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
pub(crate) const ERR_TESTS_LEFT_OUT: &str =
    "not passed: every step ended well, but not every test of these has run and passed: ";
pub(crate) const ERR_PROGRAM_FAILED: &str = " failed";
/// What a landing says while another runs, and why it stops.
pub(crate) const MSG_LAND_WAITS: &str = "land: another landing runs: this one starts when it ends";
pub(crate) const ERR_LAND_NO_PROGRAM: &str =
    "land: the program that the merge puts in the main checkout was not built, and main is as it was";
pub(crate) const ERR_LAND_ON_MAIN: &str = "land: run on the branch to land, not on main";
pub(crate) const ERR_LAND_NOT_COMMITTED: &str =
    "land: commit the code first: a landing checks what the branch has committed";
pub(crate) const ERR_LAND_NO_MAIN: &str = "land: main is checked out in no folder";
pub(crate) const ERR_LAND_CONFLICT: &str =
    "land: the rebase onto main meets a conflict: resolve it by hand, then land again";
pub(crate) const ERR_LAND_MAIN_MOVED: &str =
    "land: main moved during the check, so what was checked is not what would land: land again";
pub(crate) const ERR_LAND_TOO_LARGE: &str =
    "land: what was made in the main checkout and the worktree takes too much: ";
pub(crate) const MSG_LAND_DELETE_BUILDS: &str =
    "\ndelete some of these folders of builds with rm, each by itself; the \
next build makes again what it needs:";
/// What a landing says at its end, before the names of the trials left and before the size of the whole folder.
pub(crate) const MSG_LAND_TRIALS_LEFT: &str = "left in ";
pub(crate) const MSG_LAND_FOLDER_SIZE: &str = "the whole folder of the repository takes ";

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

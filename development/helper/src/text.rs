// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the helper prints for a person: its usage, each subcommand's arguments and what it does, and its refusals.

pub(crate) const MSG_USAGE: &str =
    "usage: llamatron-helper SUBCOMMAND [ARGUMENTS], or SUBCOMMAND --help for one";
pub(crate) const MSG_SUBCOMMAND_LINE: &str = "  {name} {arguments}\n      {description}";
pub(crate) const MSG_SUBCOMMAND_HELP: &str =
    "usage: llamatron-helper {name} {arguments}\n\n{description}";
pub(crate) const MSG_NO_SUCH_SUBCOMMAND: &str = "llamatron-helper: no subcommand called ({name})";
pub(crate) const MSG_SCRIPT_NOT_STARTED: &str = "llamatron-helper: cannot start ({command})";

pub(crate) const MSG_NO_ARGUMENTS: &str = "";
pub(crate) const MSG_FILES_ARGUMENTS: &str = "[FILE ...]";

pub(crate) const MSG_CHECK_BEFORE_COMMIT: &str =
    "Everything a commit needs to pass: every check- subcommand, rustfmt, \
clippy, the tests, the build, and the comparisons a change can affect.";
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
    "No object of the model offering a door that reads or writes a setting \
by its name, and no file going through one; the files named, or else every Rust file.";
pub(crate) const MSG_CHECK_PAGE_DRAWING_ARGUMENTS: &str = "[--widgets] [FILE ...]";
pub(crate) const MSG_CHECK_PAGE_DRAWING: &str =
    "No page counting a text's characters, padding text with a format or \
writing a box character of its own; the files named, or else every page and widget.";
pub(crate) const MSG_CHECK_RETIRED_NAMES: &str =
    "No name or comment pointing at the retired program; the files named, or \
else every Rust file of src/.";
pub(crate) const MSG_CHECK_SCREENS_ARGUMENTS: &str = "[SET ...] [--all]";
pub(crate) const MSG_CHECK_SCREENS: &str = "Every key every page offers pressed at each kind of place, on the sets \
named, every example with --all, or else the sets that hold every kind of page; a panic, a layout broken at 80x24 or \
160x50, or a key that does nothing fails it.";
pub(crate) const MSG_CHECK_SHARED_KEYS: &str =
    "No two bindings of the key table holding the same keys, legend name and \
word; the files named, or else the whole key table.";
pub(crate) const MSG_CHECK_TOUCHED_FUNCTIONS: &str =
    "Every function the working tree changes held whole to the counted \
rules of a function's shape; the files named, or else the changed files.";
pub(crate) const MSG_CHECK_UNUSED_ITEMS: &str =
    "Every public item that nothing names; the files named, or else every \
Rust file.";

pub(crate) const MSG_COMPARE_ARGUMENTS: &str =
    "[--only TEXT] [--record-approved-export-change] [--print FILE]";
pub(crate) const MSG_COMPARE_STEP: &str =
    "What llamatron makes of every example and test set at the step the \
subcommand names, held to the frozen or the committed answers.";
pub(crate) const MSG_COMPARE_SCREENS_ARGUMENTS: &str =
    "[--only TEXT] [--differences N] [--baseline]";
pub(crate) const MSG_COMPARE_ALL: &str =
    "Every compare- subcommand in turn, as the push runs them, stopping at the \
first that fails.";

pub(crate) const MSG_GENERATE_DIAGRAMS_ARGUMENTS: &str = "[--check]";
pub(crate) const MSG_GENERATE_DIAGRAMS: &str =
    "The crates diagram in development/developer_docs/ARCHITECTURE.md \
rewritten from the code, or with --check, a failure where it is out of date.";
pub(crate) const MSG_GENERATE_DOCS: &str = "The documentation website built into output/web_docs/.";
pub(crate) const MSG_GENERATE_KEYMAP_ARGUMENTS: &str = "[--out FILE]";
pub(crate) const MSG_GENERATE_KEYMAP: &str =
    "Every page's keys, walked from the program, written to \
.claude/reference/KEYMAP.md or the file named.";
pub(crate) const MSG_GENERATE_SCREENSHOTS_ARGUMENTS: &str = "[FOLDER]";
pub(crate) const MSG_GENERATE_SCREENSHOTS: &str =
    "The documents' screenshots, each a screen drawn as a terminal \
picture, written to docs/screenshots/ or the folder named.";

pub(crate) const MSG_SHOW_DOCS_ARGUMENTS: &str = "[--port N] [--no-browser]";
pub(crate) const MSG_SHOW_DOCS: &str =
    "The built documentation website served on this computer and opened in the \
browser.";
pub(crate) const MSG_SHOW_HEADROOM_ARGUMENTS: &str = "[effects | oscillators] [all] [RATE]";
pub(crate) const MSG_SHOW_HEADROOM: &str = "The built-in synths timed against the audio thread's block: the costliest \
of each kind, every one with all, or only the effects' or the oscillators' table, at 44.1 and 48 kHz or the rate given.";
pub(crate) const MSG_SHOW_LOC: &str = "The lines of Rust in each crate.";
pub(crate) const MSG_SHOW_SCREEN_ARGUMENTS: &str = "SET KEYS WIDTH HEIGHT";
pub(crate) const MSG_SHOW_SCREEN: &str =
    "The screen a set shows after the keys in the file KEYS, at the size given.";
pub(crate) const MSG_SHOW_SCREENSHOT_CHANGES_ARGUMENTS: &str = "BEFORE AFTER";
pub(crate) const MSG_SHOW_SCREENSHOT_CHANGES: &str =
    "Each screenshot in AFTER that differs from BEFORE, its lines a \
person sees printed before and after.";
pub(crate) const MSG_SHOW_STEP_ARGUMENTS: &str = "STEP SET";
pub(crate) const MSG_SHOW_STEP: &str =
    "What one comparison step makes of a set, printed as the comparisons hold it to \
its answer.";

pub(crate) const MSG_BUMP_ARGUMENTS: &str = "[--before-push]";
pub(crate) const MSG_BUMP: &str =
    "The version's build number raised, or with --before-push, raised only where the \
program's Rust changed since the last push.";
pub(crate) const MSG_CLEAN: &str =
    "Everything the builds and the tools make and can make again removed, output/ and \
.venv/ kept.";
pub(crate) const MSG_COMMIT_ARGUMENTS: &str = "FILE ... < MESSAGE";
pub(crate) const MSG_COMMIT: &str = "The files named committed with the message read from the input, refused where \
check-before-commit has not passed on them as they stand; the builds a newer one replaced removed after.";
pub(crate) const MSG_EXPORT_ARGUMENTS: &str = "SET OUT.wav";
pub(crate) const MSG_EXPORT: &str = "A set's current song exported to a WAV file, as Ctrl+X does.";
pub(crate) const MSG_HOOK_ARGUMENTS: &str = "[--stop]";
pub(crate) const MSG_HOOK: &str =
    "The check Claude Code runs before each shell command, read from the input, or at \
the end of a turn with --stop.";
pub(crate) const MSG_INSTALL_TOOLS_ARGUMENTS: &str = "[--yes]";
pub(crate) const MSG_INSTALL_TOOLS: &str =
    "The commit check's own tools offered for install, each on a yes, or all at \
once with --yes.";
pub(crate) const MSG_PLAY_ARGUMENTS: &str = "SET [SECONDS]";
pub(crate) const MSG_PLAY: &str =
    "A set's first scene played in real time for the seconds given, into \
LLAMATRON_AUDIO_DEVICE or the computer's own output.";
pub(crate) const MSG_PRUNE_BUILDS_ARGUMENTS: &str = "[--dry-run]";
pub(crate) const MSG_PRUNE_BUILDS: &str =
    "The builds in src/target/ that a newer build of the same thing replaced \
removed, the newest of each kept.";
pub(crate) const MSG_PUBLISH_DOCS: &str =
    "The built website pushed as the whole of the gh-pages branch, once main is \
pushed.";
pub(crate) const MSG_SERVE: &str =
    "Comparison steps answered one after another on one process, a step and a set read \
on each line: what the comparisons start, not typed by a person.";

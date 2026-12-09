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

pub(crate) const MSG_NO_ARGUMENTS: &str = "";
pub(crate) const MSG_FILES_ARGUMENTS: &str = "[FILE ...]";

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

pub(crate) const MSG_GENERATE_KEYMAP_ARGUMENTS: &str = "[--out FILE]";
pub(crate) const MSG_GENERATE_KEYMAP: &str =
    "Every page's keys, walked from the program, written to \
.claude/reference/KEYMAP.md or the file named.";
pub(crate) const MSG_GENERATE_SCREENSHOTS_ARGUMENTS: &str = "[FOLDER]";
pub(crate) const MSG_GENERATE_SCREENSHOTS: &str =
    "The documents' screenshots, each a screen drawn as a terminal \
picture, written to docs/screenshots/ or the folder named.";

pub(crate) const MSG_SHOW_HEADROOM_ARGUMENTS: &str = "[effects | oscillators] [all] [RATE]";
pub(crate) const MSG_SHOW_HEADROOM: &str = "The built-in synths timed against the audio thread's block: the costliest \
of each kind, every one with all, or only the effects' or the oscillators' table, at 44.1 and 48 kHz or the rate given.";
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

pub(crate) const MSG_SERVE: &str =
    "Comparison steps answered one after another on one process, a step and a set read \
on each line: what the comparisons start, not typed by a person.";

pub(crate) const MSG_COMPARE_ARGUMENTS: &str =
    "[--only TEXT] [--record-approved-export-change] [--print FILE]";
pub(crate) const MSG_COMPARE_STEP: &str =
    "What llamatron makes of every example and test set at the step the \
subcommand names, held to the retired program's frozen answers or llamatron's committed ones.";
pub(crate) const MSG_COMPARE_ALL_ARGUMENTS: &str = "[--only TEXT]";
pub(crate) const MSG_COMPARE_ALL: &str =
    "Every compare- step in turn, as the push runs them, stopping at the first \
that fails.";

pub(crate) const MSG_COMPARE_OLDER: &str =
    "{count} sets saved in a layout llamatron no longer reads, counted apart";
pub(crate) const MSG_COMPARE_RECORDED: &str =
    "{count} sets changed since the answers were frozen had \
llamatron's answers recorded as approved";
pub(crate) const MSG_COMPARE_CHANGED: &str =
    "{count} sets changed since the answers were frozen, held \
to llamatron's own committed answers";
pub(crate) const MSG_COMPARE_NOT_HELD: &str = "{path}: not held: {text}";
pub(crate) const MSG_COMPARE_DIFFERS: &str = "{path}: {text}";
pub(crate) const MSG_COMPARE_COUNT: &str = "{count} of {total} sets differ";
pub(crate) const MSG_COMPARE_COUNT_SKIPPING: &str =
    "{count} of {total} sets differ, {number} skipped as the step does not apply";
pub(crate) const MSG_NO_ANSWER_RECORDED: &str = "no answer recorded";
pub(crate) const MSG_STEP_PANICKED: &str = "{path}: the step panicked";
pub(crate) const MSG_DIFFERS_FROM_CHECKSUM: &str =
    "differs from the checksum of the approved answer";
pub(crate) const MSG_LENGTHS_DIFFER: &str = "lengths {first} and {other}";
pub(crate) const MSG_FIRST_DIFFERENCE: &str = "at {place}: held {first!r}, made {other!r}";
pub(crate) const ERR_ANSWERS_NOT_RECORDED: &str = "the answers could not be recorded: {problem}";

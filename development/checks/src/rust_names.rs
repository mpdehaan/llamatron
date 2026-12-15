// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Names of the Rust language and its tools that the commit check's readers look for: macros, crate roots, lints and methods.

pub(crate) const ALLOC: &str = "alloc";
pub(crate) const ASSERT: &str = "assert";
pub(crate) const ASSERT_EQ: &str = "assert_eq";
pub(crate) const ASSERT_NE: &str = "assert_ne";
pub(crate) const CHARS: &str = "chars";
pub(crate) const CORE: &str = "core";
/// The libraries that open the sound card and MIDI ports.
pub(crate) const CPAL: &str = "cpal";
pub(crate) const COREMIDI: &str = "coremidi";
pub(crate) const MIDIR: &str = "midir";
pub(crate) const COMMAND: &str = "command";
pub(crate) const COUNT: &str = "count";
pub(crate) const CRATE: &str = "crate";
pub(crate) const DERIVE: &str = "derive";
pub(crate) const DEBUG_ASSERT: &str = "debug_assert";
pub(crate) const DEBUG_ASSERT_EQ: &str = "debug_assert_eq";
pub(crate) const DEBUG_ASSERT_NE: &str = "debug_assert_ne";
pub(crate) const DIFF: &str = "diff";
pub(crate) const EPRINT: &str = "eprint";
pub(crate) const EPRINTLN: &str = "eprintln";
pub(crate) const EXCESSIVE_NESTING: &str = "excessive_nesting";
pub(crate) const EXPECT: &str = "expect";
pub(crate) const EXPECT_ERR: &str = "expect_err";
pub(crate) const FN_PARAMS_EXCESSIVE_BOOLS: &str = "fn_params_excessive_bools";
pub(crate) const FORMAT: &str = "format";
pub(crate) const CFG: &str = "cfg";
pub(crate) const FROZEN_TREE: &str = "py_legacy";
pub(crate) const RETIRED_LANGUAGE_WORD: &str = "python";
pub(crate) const TEST: &str = "test";
pub(crate) const IGNORE: &str = "ignore";
pub(crate) const TEST_NAMES: &str = "test_names";
/// The window's main-paths test, the walk it runs, and the walk's steps, which check-main-paths looks for.
pub(crate) const MAIN_PATHS_TEST: &str = "every_main_path_opens_moves_between_and_leaves_pages";
pub(crate) const MAIN_PATHS_WALK: &str = "walk_every_main_path";
pub(crate) const MAIN_PATHS_STEPS: [&str; 8] = [
    "the_export_dialog_lists_every_export_and_cancel_closes_it",
    "the_window_opens_on_no_dialog",
    "a_digit_chooses_a_mode_from_the_glass_and_types_on_a_number_field",
    "a_clips_pattern_opens_by_j_from_the_clips_page",
    "every_top_bar_button_answers_and_arrange_still_opens",
    "the_keys_list_opens_and_closes_and_arrange_still_opens",
    "every_kind_of_page_the_set_leads_to_was_opened",
    "sidebar_rows",
];
pub(crate) const GIT: &str = "git";
pub(crate) const LIB_FILE: &str = "lib.rs";
pub(crate) const MAIN: &str = "main";
pub(crate) const MAIN_FILE: &str = "main.rs";
pub(crate) const MATCHES: &str = "matches";
pub(crate) const MOD_FILE: &str = "mod.rs";
pub(crate) const NEW: &str = "new";
pub(crate) const PANIC: &str = "panic";
pub(crate) const PRINT: &str = "print";
pub(crate) const PRINTLN: &str = "println";
pub(crate) const PUSH: &str = "push";
pub(crate) const SELF: &str = "self";
pub(crate) const SET: &str = "set";
pub(crate) const SHOW: &str = "show";
pub(crate) const SRC: &str = "src";
pub(crate) const DEVELOPMENT: &str = "development";
pub(crate) const RUST_EXTENSION: &str = "rs";
pub(crate) const STD: &str = "std";
pub(crate) const STORE: &str = "store";
pub(crate) const SUFFIX_DOT: char = '.';
pub(crate) const SUPER: &str = "super";
pub(crate) const SWAP: &str = "swap";
pub(crate) const TARGET: &str = "target";
pub(crate) const TODO: &str = "todo";
pub(crate) const TOO_MANY_ARGUMENTS: &str = "too_many_arguments";
pub(crate) const UNIMPLEMENTED: &str = "unimplemented";
pub(crate) const UNREACHABLE: &str = "unreachable";
pub(crate) const VEC: &str = "vec";
pub(crate) const WRITE: &str = "write";
pub(crate) const WRITELN: &str = "writeln";
pub(crate) const ALL: &str = "all";
pub(crate) const ANY: &str = "any";
pub(crate) const CLONED: &str = "cloned";
pub(crate) const COPIED: &str = "copied";
pub(crate) const ENUMERATE: &str = "enumerate";
pub(crate) const FILTER: &str = "filter";
pub(crate) const FIND: &str = "find";
pub(crate) const FIND_MAP: &str = "find_map";
pub(crate) const INTO_ITER: &str = "into_iter";
pub(crate) const ITER: &str = "iter";
pub(crate) const ITER_MUT: &str = "iter_mut";
pub(crate) const KEYS: &str = "keys";
pub(crate) const LINES: &str = "lines";
pub(crate) const POSITION: &str = "position";
pub(crate) const REV: &str = "rev";
pub(crate) const RPOSITION: &str = "rposition";
pub(crate) const VALUES: &str = "values";

/// The methods that start a walk over a data structure.
pub(crate) const WALK_STARTS: [&str; 7] = [ITER, ITER_MUT, INTO_ITER, VALUES, KEYS, CHARS, LINES];
/// The steps of a chain that search or test, each asking a question of what is walked.
pub(crate) const ASKING_STEPS: [&str; 7] = [FIND, FIND_MAP, POSITION, RPOSITION, ANY, ALL, FILTER];
/// The steps that only start a walk or pass it on, doing no work of their own.
pub(crate) const PASSING_STEPS: [&str; 7] =
    [ITER, ITER_MUT, INTO_ITER, COPIED, CLONED, REV, ENUMERATE];

/// The words of Rust that are no names, with the two variants of an option, which code reads as it reads keywords.
pub(crate) const KEYWORDS: [&str; 40] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "None", "Some",
];

/// The program's own methods and modules the readers of its settings and pages look for.
pub(crate) const SETTINGS: &str = "settings";
pub(crate) const SETTINGS_MUT: &str = "settings_mut";
pub(crate) const GET: &str = "get";
pub(crate) const OWN: &str = "own";
pub(crate) const HELD: &str = "held";
pub(crate) const CHANGE: &str = "change";
pub(crate) const NAME: &str = "name";
pub(crate) const ID: &str = "id";
pub(crate) const OPTIONAL: &str = "optional";
pub(crate) const DEFAULTING_TO: &str = "defaulting_to";
pub(crate) const NUMBER: &str = "number";
pub(crate) const CHOICE: &str = "choice";
pub(crate) const TOGGLE: &str = "toggle";
pub(crate) const TOGGLE_FROM: &str = "toggle_from";
pub(crate) const PICKER: &str = "picker";
pub(crate) const STEPPED_PICKER: &str = "stepped_picker";
pub(crate) const TEXT: &str = "text";
pub(crate) const GAUGES: &str = "gauges";

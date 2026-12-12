// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Names of the Rust language and its tools that the commit check's readers look for: macros, crate roots, lints and methods.

pub const ALLOC: &str = "alloc";
pub const ASSERT: &str = "assert";
pub const ASSERT_EQ: &str = "assert_eq";
pub const ASSERT_NE: &str = "assert_ne";
pub const CHARS: &str = "chars";
pub const CORE: &str = "core";
pub const COUNT: &str = "count";
pub const CRATE: &str = "crate";
pub const DEBUG_ASSERT: &str = "debug_assert";
pub const DEBUG_ASSERT_EQ: &str = "debug_assert_eq";
pub const DEBUG_ASSERT_NE: &str = "debug_assert_ne";
pub const DIFF: &str = "diff";
pub const EPRINT: &str = "eprint";
pub const EPRINTLN: &str = "eprintln";
pub const EXCESSIVE_NESTING: &str = "excessive_nesting";
pub const EXPECT: &str = "expect";
pub const EXPECT_ERR: &str = "expect_err";
pub const FN_PARAMS_EXCESSIVE_BOOLS: &str = "fn_params_excessive_bools";
pub const FORMAT: &str = "format";
pub const CFG: &str = "cfg";
pub const FROZEN_TREE: &str = "py_legacy";
pub const RETIRED_LANGUAGE_WORD: &str = "python";
pub const TEST: &str = "test";
pub const IGNORE: &str = "ignore";
pub const TEST_NAMES: &str = "test_names";
/// The window's main-paths test, the walk it runs, and the walk's steps, which check-main-paths looks for.
pub const MAIN_PATHS_TEST: &str = "every_main_path_opens_moves_between_and_leaves_pages";
pub const MAIN_PATHS_WALK: &str = "walk_every_main_path";
pub const MAIN_PATHS_STEPS: [&str; 8] = [
    "the_export_dialog_lists_every_export_and_cancel_closes_it",
    "every_page_file_reads_and_the_window_opens_on_no_dialog",
    "a_digit_chooses_a_mode_from_the_glass_and_types_on_a_number_field",
    "a_clips_pattern_opens_by_j_from_the_clips_page",
    "every_top_bar_button_answers_and_arrange_still_opens",
    "the_keys_list_opens_and_closes_and_arrange_still_opens",
    "every_kind_of_page_the_samples_hold_was_opened",
    "sidebar_rows",
];
pub const GIT: &str = "git";
pub const LIB_FILE: &str = "lib.rs";
pub const MAIN: &str = "main";
pub const MAIN_FILE: &str = "main.rs";
pub const MATCHES: &str = "matches";
pub const MOD_FILE: &str = "mod.rs";
pub const NEW: &str = "new";
pub const PANIC: &str = "panic";
pub const PRINT: &str = "print";
pub const PRINTLN: &str = "println";
pub const PUSH: &str = "push";
pub const SELF: &str = "self";
pub const SET: &str = "set";
pub const SET_WRITTEN: &str = "set_written";
pub const SHOW: &str = "show";
pub const SRC: &str = "src";
pub const DEVELOPMENT: &str = "development";
pub const RUST_EXTENSION: &str = "rs";
pub const STD: &str = "std";
pub const STORE: &str = "store";
pub const STORED_VALUE: &str = "stored_value";
pub const SUFFIX_DOT: char = '.';
pub const SUPER: &str = "super";
pub const SWAP: &str = "swap";
pub const TARGET: &str = "target";
pub const TODO: &str = "todo";
pub const TOO_MANY_ARGUMENTS: &str = "too_many_arguments";
pub const UNIMPLEMENTED: &str = "unimplemented";
pub const UNREACHABLE: &str = "unreachable";
pub const VEC: &str = "vec";
pub const WRITE: &str = "write";
pub const WRITELN: &str = "writeln";
pub const ALL: &str = "all";
pub const ANY: &str = "any";
pub const CLONED: &str = "cloned";
pub const COPIED: &str = "copied";
pub const ENUMERATE: &str = "enumerate";
pub const FILTER: &str = "filter";
pub const FIND: &str = "find";
pub const FIND_MAP: &str = "find_map";
pub const INTO_ITER: &str = "into_iter";
pub const ITER: &str = "iter";
pub const ITER_MUT: &str = "iter_mut";
pub const KEYS: &str = "keys";
pub const LINES: &str = "lines";
pub const POSITION: &str = "position";
pub const REV: &str = "rev";
pub const RPOSITION: &str = "rposition";
pub const VALUES: &str = "values";

/// The methods that start a walk over a data structure.
pub const WALK_STARTS: [&str; 7] = [ITER, ITER_MUT, INTO_ITER, VALUES, KEYS, CHARS, LINES];
/// The steps of a chain that search or test, each asking a question of what is walked.
pub const ASKING_STEPS: [&str; 7] = [FIND, FIND_MAP, POSITION, RPOSITION, ANY, ALL, FILTER];
/// The steps that only start a walk or pass it on, doing no work of their own.
pub const PASSING_STEPS: [&str; 7] = [ITER, ITER_MUT, INTO_ITER, COPIED, CLONED, REV, ENUMERATE];

/// The words of Rust that are no names, with the two variants of an option, which code reads as it reads keywords.
pub const KEYWORDS: [&str; 40] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "None", "Some",
];

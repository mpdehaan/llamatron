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
/// thiserror's attribute on a field that makes its variant by a conversion from the field's type.
pub(crate) const FROM: &str = "from";
pub(crate) const CFG: &str = "cfg";
/// The attribute a doc comment is written as.
pub(crate) const DOC: &str = "doc";
/// The word that gives an imported item another name.
pub(crate) const AS: &str = "as";
pub(crate) const FROZEN_TREE: &str = "py_legacy";
pub(crate) const RETIRED_LANGUAGE_WORD: &str = "python";
pub(crate) const TEST: &str = "test";
/// The words a function's name starts with where it presses keys or types, as the window's tests name them.
pub(crate) const PRESS: &str = "press";
pub(crate) const TYPE: &str = "type";
/// The endings of an ordinal, such as the `nd` of `2nd`.
pub(crate) const ORDINAL_ENDINGS: [&str; 4] = ["st", "nd", "rd", "th"];
/// The family of licenses that `0BSD` names a member of.
pub(crate) const LICENSE_FAMILY: &str = "BSD";
pub(crate) const IGNORE: &str = "ignore";
pub(crate) const TEST_NAMES: &str = "test_names";
/// The tests that walk the window's main paths, the walk each runs, in the tests' order, and the walks' steps, which
/// check-main-paths looks for.
pub(crate) const MAIN_PATHS_TESTS: [&str; 4] = [
    "every_kind_of_page_opens_by_each_way_in_and_is_left_for_arrange",
    "every_region_of_the_window_is_reached_by_the_arrows_alone",
    "a_patterns_drawings_the_top_bar_and_help_show_whole_at_every_size",
    "a_patterns_page_takes_keys_and_clicks_on_its_drawings_and_in_its_dialogs",
];
pub(crate) const MAIN_PATHS_WALKS: [&str; 4] = [
    "open_and_leave_every_kind_of_page",
    "reach_every_region_by_the_arrows",
    "show_pages_whole_at_every_size",
    "edit_a_pattern_by_keys_and_clicks",
];
pub(crate) const MAIN_PATHS_STEPS: [&str; 8] = [
    "the_export_dialog_lists_every_export_and_cancel_closes_it",
    "the_window_opens_on_no_dialog",
    "a_control_key_chooses_a_mode_from_the_glass_and_from_a_number_field",
    "a_clips_pattern_opens_by_j_from_the_clips_page",
    "every_top_bar_button_answers_and_arrange_still_opens",
    "the_keys_list_opens_and_closes_and_arrange_still_opens",
    "every_kind_of_page_the_set_leads_to_was_opened",
    "sidebar_rows",
];
pub(crate) const GIT: &str = "git";
/// git's subcommand that lists the lines of files.
pub(crate) const GREP: &str = "grep";
pub(crate) const LIB_FILE: &str = "lib.rs";
/// The macro that defines a macro.
pub(crate) const MACRO_RULES: &str = "macro_rules";
/// The method that converts an error by hand, the type a fallible result is written with, and the texts.
pub(crate) const MAP_ERR: &str = "map_err";
pub(crate) const RESULT: &str = "Result";
/// The program that writes a Rust file in the project's form.
pub(crate) const RUSTFMT: &str = "rustfmt";
pub(crate) const STRING: &str = "String";
pub(crate) const STR: &str = "str";
pub(crate) const MAIN: &str = "main";
/// The word of a `cfg` that builds an item everywhere but where it names.
pub(crate) const NOT: &str = "not";
pub(crate) const MAIN_FILE: &str = "main.rs";
/// The file that makes a folder a crate or a workspace.
pub(crate) const MANIFEST: &str = "Cargo.toml";
/// The extension of the list of source files a build leaves beside each program.
pub(crate) const BUILT_FROM_EXTENSION: &str = "d";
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
pub(crate) const LEGACY: &str = "legacy";
pub(crate) const STD: &str = "std";
pub(crate) const STORE: &str = "store";
/// The standard library's options a file is opened with, each set by a yes or no its name says.
pub(crate) const APPEND: &str = "append";
pub(crate) const CREATE: &str = "create";
pub(crate) const CREATE_NEW: &str = "create_new";
pub(crate) const READ: &str = "read";
pub(crate) const SUFFIX_DOT: char = '.';
pub(crate) const SUPER: &str = "super";
pub(crate) const SWAP: &str = "swap";
pub(crate) const TARGET: &str = "target";
/// The folders no one of llamatron writes: the build's output, and the window's page's installed packages, some of
/// which ship Rust of their own.
pub(crate) const NOT_WRITTEN_HERE: [&str; 2] = [TARGET, "node_modules"];
pub(crate) const TODO: &str = "todo";
pub(crate) const TOO_MANY_ARGUMENTS: &str = "too_many_arguments";
pub(crate) const UNIMPLEMENTED: &str = "unimplemented";
pub(crate) const UNREACHABLE: &str = "unreachable";
pub(crate) const VEC: &str = "vec";
pub(crate) const WRITE: &str = "write";
pub(crate) const WRITELN: &str = "writeln";
pub(crate) const CLONED: &str = "cloned";
pub(crate) const COPIED: &str = "copied";
pub(crate) const ENUMERATE: &str = "enumerate";
pub(crate) const INTO_ITER: &str = "into_iter";
pub(crate) const ITER: &str = "iter";
pub(crate) const ITER_MUT: &str = "iter_mut";
pub(crate) const KEYS: &str = "keys";
pub(crate) const LINES: &str = "lines";
pub(crate) const REV: &str = "rev";
pub(crate) const VALUES: &str = "values";

/// The methods that start a walk over a data structure.
pub(crate) const WALK_STARTS: [&str; 7] = [ITER, ITER_MUT, INTO_ITER, VALUES, KEYS, CHARS, LINES];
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

/// The program's crates, by the names their lines in `.claude/core/CODE.md` give them (`CORE` above among them), and
/// the words of a manifest and of those lines the check of the crates' lines reads.
pub(crate) const MATH: &str = "math";
pub(crate) const STRINGS: &str = "strings";
pub(crate) const MIDI: &str = "midi";
pub(crate) const MUSIC_THEORY: &str = "music_theory";
pub(crate) const SYNTHESIS: &str = "synthesis";
pub(crate) const MODEL: &str = "model";
pub(crate) const ENGINE: &str = "engine";
pub(crate) const IMPORTERS: &str = "importers";
pub(crate) const EXPORTERS: &str = "exporters";
pub(crate) const SONG_WRITING: &str = "song_writing";
pub(crate) const AUDIO_THREAD: &str = "audio_thread";
pub(crate) const PLUGIN_HOST: &str = "plugin_host";
pub(crate) const BACKEND: &str = "backend";
pub(crate) const DRAWING: &str = "drawing";
pub(crate) const DOCUMENT: &str = "document";
pub(crate) const PLAYBACK: &str = "playback";
pub(crate) const SESSION: &str = "session";
pub(crate) const UX: &str = "ux";
pub(crate) const UX_TAURI: &str = "ux_tauri";
pub(crate) const TESTS: &str = "tests";
pub(crate) const TEST_PLUGINS: &str = "test_plugins";
pub(crate) const WORKSPACE: &str = "workspace";
pub(crate) const MEMBERS: &str = "members";
pub(crate) const PACKAGE: &str = "package";
pub(crate) const DEPENDENCIES: &str = "dependencies";
pub(crate) const PATH: &str = "path";
pub(crate) const BELOW: &str = "below";

/// The feature a crate lends its tests' helpers to other crates' tests by.
pub(crate) const TESTING: &str = "testing";
/// The type of a yes or no.
pub(crate) const BOOL: &str = "bool";
/// The cases of the standard library's `Result`, and those of its `Option`.
pub(crate) const OK: &str = "Ok";
pub(crate) const ERR: &str = "Err";
pub(crate) const SOME: &str = "Some";
pub(crate) const NONE: &str = "None";
/// The methods that join, pick out or gather what a walk passes, given no closure.
pub(crate) const GATHERING_STEPS: [&str; 14] = [
    "chain",
    "collect",
    "count",
    "flatten",
    "next",
    "peekable",
    "product",
    "skip",
    "step_by",
    "sum",
    "take",
    "unzip",
    "values_mut",
    "zip",
];
/// The methods of the standard library that a method of the program's may share its name with, so that a call of one
/// is not taken for the program's own.
pub(crate) const STANDARD_METHODS: [&str; 183] = [
    "abs",
    "all",
    "and_then",
    "any",
    "as_bytes",
    "as_mut",
    "as_ref",
    "as_slice",
    "as_str",
    "borrow",
    "borrow_mut",
    "bytes",
    "ceil",
    "chain",
    "chars",
    "checked_add",
    "checked_sub",
    "chunks",
    "clamp",
    "clear",
    "clone",
    "cloned",
    "cmp",
    "collect",
    "contains",
    "contains_key",
    "copied",
    "copy_from_slice",
    "copysign",
    "cos",
    "count",
    "dedup",
    "default",
    "div_euclid",
    "drain",
    "drop",
    "ends_with",
    "entry",
    "enumerate",
    "eq",
    "err",
    "exp",
    "exp2",
    "expect",
    "extend",
    "fill",
    "filter",
    "filter_map",
    "find",
    "first",
    "first_mut",
    "flat_map",
    "flatten",
    "floor",
    "flush",
    "fmt",
    "fold",
    "for_each",
    "fract",
    "from",
    "from_bits",
    "from_str",
    "get",
    "get_mut",
    "hash",
    "insert",
    "into",
    "into_iter",
    "is_empty",
    "is_err",
    "is_finite",
    "is_nan",
    "is_none",
    "is_none_or",
    "is_ok",
    "is_some",
    "is_some_and",
    "iter",
    "iter_mut",
    "join",
    "keys",
    "last",
    "last_mut",
    "len",
    "lines",
    "ln",
    "load",
    "lock",
    "log10",
    "log2",
    "map",
    "map_err",
    "map_or",
    "map_or_else",
    "max",
    "max_by",
    "max_by_key",
    "min",
    "min_by",
    "min_by_key",
    "mul_add",
    "ne",
    "new",
    "next",
    "nth",
    "ok",
    "ok_or",
    "ok_or_else",
    "or_default",
    "or_else",
    "or_insert",
    "or_insert_with",
    "parse",
    "partial_cmp",
    "partition",
    "peek",
    "peekable",
    "pop",
    "position",
    "powf",
    "powi",
    "product",
    "push",
    "read",
    "recip",
    "recv",
    "rem_euclid",
    "remove",
    "replace",
    "resize",
    "retain",
    "rev",
    "round",
    "saturating_add",
    "saturating_sub",
    "send",
    "set",
    "signum",
    "sin",
    "skip",
    "skip_while",
    "sort",
    "sort_by",
    "sort_by_key",
    "sort_unstable",
    "sort_unstable_by_key",
    "split",
    "split_at",
    "sqrt",
    "starts_with",
    "step_by",
    "store",
    "sum",
    "swap",
    "take",
    "take_while",
    "tanh",
    "then",
    "then_some",
    "to_bits",
    "to_lowercase",
    "to_owned",
    "to_string",
    "to_uppercase",
    "to_vec",
    "trim",
    "truncate",
    "trunc",
    "try_from",
    "try_into",
    "unwrap",
    "unwrap_or",
    "unwrap_or_default",
    "unwrap_or_else",
    "unzip",
    "values",
    "values_mut",
    "windows",
    "with_capacity",
    "wrapping_add",
    "wrapping_sub",
    "write",
    "zip",
];

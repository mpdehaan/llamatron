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
pub const DOC: &str = "doc";
pub const FROZEN_TREE: &str = "py_legacy";
pub const RETIRED_LANGUAGE_WORD: &str = "python";
pub const TEST: &str = "test";
pub const GIT: &str = "git";
pub const LIB_FILE: &str = "lib.rs";
pub const MAIN_FILE: &str = "main.rs";
pub const MATCHES: &str = "matches";
pub const MOD_FILE: &str = "mod.rs";
pub const NEW: &str = "new";
pub const PANIC: &str = "panic";
pub const PRINT: &str = "print";
pub const PRINTLN: &str = "println";
pub const SELF: &str = "self";
pub const SET: &str = "set";
pub const SHOW: &str = "show";
pub const SRC: &str = "src";
pub const DEVELOPMENT: &str = "development";
pub const RUST_EXTENSION: &str = "rs";
pub const STD: &str = "std";
pub const STORE: &str = "store";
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

/// The words of Rust that are no names, with the two variants of an option, which code reads as it reads keywords.
pub const KEYWORDS: [&str; 40] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "None", "Some",
];

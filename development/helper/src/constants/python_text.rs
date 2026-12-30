// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of Python by which the hook finds the programs that a script starts.

/// The letters that a text may have before its quotes, and how many at most.
pub(crate) const TEXT_PREFIXES: &str = "rbfut";
pub(crate) const MOST_PREFIX_LETTERS: usize = 2;
/// The letter of a text whose backslashes mean themselves, and that of one with values filled in.
pub(crate) const RAW_LETTER: char = 'r';
pub(crate) const FILLED_LETTER: char = 'f';
pub(crate) const LONG_TEXT_QUOTES: usize = 3;
/// The characters after a backslash in a text, with what each means; every other one is not worked out.
pub(crate) const ESCAPED: [(char, char); 6] = [
    ('n', '\n'),
    ('t', '\t'),
    ('\\', '\\'),
    ('\'', '\''),
    ('"', '"'),
    ('\n', ' '),
];

pub(crate) const IMPORT: &str = "import";
pub(crate) const FROM: &str = "from";
pub(crate) const AS: &str = "as";
pub(crate) const DEFINE: &str = "def";
/// The argument of a call that hands its text to a shell.
pub(crate) const SHELL_ARGUMENT: &str = "shell";
pub(crate) const TRUE: &str = "True";
/// The method that splits a text into the words of a command.
pub(crate) const SPLIT: &str = "split";

/// Each module that starts programs, with those of its functions that do.
pub(crate) const STARTING_MODULES: [(&str, &[&str]); 4] = [
    (
        "subprocess",
        &[
            "run",
            "call",
            "check_call",
            "check_output",
            "Popen",
            "getoutput",
            "getstatusoutput",
        ],
    ),
    (
        "os",
        &[
            "system",
            "popen",
            "startfile",
            "execl",
            "execle",
            "execlp",
            "execlpe",
            "execv",
            "execve",
            "execvp",
            "execvpe",
            "spawnl",
            "spawnle",
            "spawnlp",
            "spawnlpe",
            "spawnv",
            "spawnve",
            "spawnvp",
            "spawnvpe",
            "posix_spawn",
            "posix_spawnp",
        ],
    ),
    ("pty", &["spawn"]),
    (
        "asyncio",
        &["create_subprocess_exec", "create_subprocess_shell"],
    ),
];
/// The functions that hand their text to a shell.
pub(crate) const SHELL_FUNCTIONS: [&str; 5] = [
    "system",
    "popen",
    "getoutput",
    "getstatusoutput",
    "create_subprocess_shell",
];
/// The modules and the functions that run code that is not written in the script.
pub(crate) const HIDING_MODULES: [&str; 3] = ["importlib", "runpy", "ctypes"];
pub(crate) const HIDING_FUNCTIONS: [&str; 4] = ["exec", "eval", "compile", "__import__"];
pub(crate) const PYTHON_ENDING: &str = "py";

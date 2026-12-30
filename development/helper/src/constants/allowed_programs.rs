// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of the programs that a command or a script may start, which only the user adds to; what to run in the
//! place of each program that is refused by name; and the words of these programs' options.

use crate::constants::subcommands::{
    CHECK_SHELL_COMMAND, CHECK_STALE_BUILD, CHECK_STYLE, CHECK_TEST_NAMES, EXPLAIN, PASSED,
    PROGRAM, SHOW_LANE, SHOW_TIMES,
};
use crate::shell_command::allowed_programs::{AllowedProgram, AllowedUse, RefusedProgram};
use crate::shell_command::git_calls::git_refusal;
use crate::shell_command::make_calls::make_refusal;
use crate::shell_command::program_starts::{
    command_words, found_file_commands, joined_line, python_start, shell_start, sourced_script,
    trapped_line, xargs_words, StartedBy,
};
use crate::shell_command::program_uses::{
    awk_refusal, helper_refusal, kill_refusal, place_refusal, python_refusal, shell_refusal,
    sourced_refusal,
};
use crate::text::{
    MSG_CARGO, MSG_CARGO_CHECK, MSG_CARGO_FORMAT, MSG_CARGO_TREE, MSG_COMMIT_FORM,
    MSG_FIND_CHANGES, MSG_OPENS_WINDOW, MSG_OTHER_LANGUAGE, MSG_PAGE_TOOL, MSG_PGREP,
    MSG_PICTURE_CHANGED, MSG_PREPROCESSOR, MSG_SORT_WRITES, MSG_SPLIT_ENVIRONMENT,
};

const READ_AND_PRINT: [&str; 32] = [
    "basename", "cat", "cmp", "column", "comm", "cut", "date", "df", "diff", "dirname", "du",
    "file", "fold", "grep", "head", "jq", "ls", "nl", "paste", "ps", "realpath", "sed", "shasum",
    "sleep", "stat", "strings", "tail", "tr", "type", "uniq", "wc", "which",
];
const SHELL_WORDS: [&str; 40] = [
    "[",
    ":",
    "bg",
    "break",
    "cd",
    "continue",
    "declare",
    "disown",
    "echo",
    "exit",
    "export",
    "false",
    "fg",
    "getopts",
    "integer",
    "jobs",
    "let",
    "local",
    "mapfile",
    "print",
    "printf",
    "pwd",
    "read",
    "readarray",
    "readonly",
    "return",
    "set",
    "setopt",
    "shift",
    "shopt",
    "test",
    "times",
    "true",
    "typeset",
    "ulimit",
    "umask",
    "unset",
    "unsetopt",
    "wait",
    "whence",
];
const SHELLS: [&str; 3] = ["sh", "bash", "zsh"];
const CHANGE_FILES: [&str; 5] = ["mkdir", "cp", "mv", "rm", "touch"];

pub(crate) const ALLOWED_PROGRAMS: [AllowedProgram; 24] = [
    AllowedProgram::new(&READ_AND_PRINT, AllowedUse::Any),
    AllowedProgram::new(
        &["rg"],
        AllowedUse::Without(&["--pre", "--hostname-bin"], MSG_PREPROCESSOR),
    ),
    AllowedProgram::new(
        &["sort"],
        AllowedUse::Without(&["-o", "--output"], MSG_SORT_WRITES),
    ),
    AllowedProgram::new(&["awk"], AllowedUse::Judged(awk_refusal)),
    AllowedProgram::new(
        &["find"],
        AllowedUse::Without(
            &[
                "-delete", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf", "-fls",
            ],
            MSG_FIND_CHANGES,
        ),
    )
    .starting(StartedBy::Arguments(found_file_commands)),
    AllowedProgram::new(
        &["sips"],
        AllowedUse::WithOptions(&["-g", "--getProperty", "--oneLine"], MSG_PICTURE_CHANGED),
    ),
    AllowedProgram::new(&SHELL_WORDS, AllowedUse::Any),
    AllowedProgram::new(&["command"], AllowedUse::Any)
        .starting(StartedBy::Arguments(command_words)),
    AllowedProgram::new(&["builtin", "noglob", "nohup"], AllowedUse::Any)
        .starting(StartedBy::WordsAfter(&[], 0)),
    AllowedProgram::new(&["exec"], AllowedUse::Any).starting(StartedBy::WordsAfter(&["-a"], 0)),
    AllowedProgram::new(&["time"], AllowedUse::Any).starting(StartedBy::WordsAfter(&["-o"], 0)),
    AllowedProgram::new(
        &["env"],
        AllowedUse::Without(&["-S", "--split-string"], MSG_SPLIT_ENVIRONMENT),
    )
    .starting(StartedBy::WordsAfter(
        &["-u", "--unset", "-C", "--chdir", "-P"],
        0,
    )),
    AllowedProgram::new(&["timeout"], AllowedUse::Any).starting(StartedBy::WordsAfter(
        &["-k", "--kill-after", "-s", "--signal"],
        1,
    )),
    AllowedProgram::new(&["xargs"], AllowedUse::Any).starting(StartedBy::Arguments(xargs_words)),
    AllowedProgram::new(&["eval"], AllowedUse::Any).starting(StartedBy::Arguments(joined_line)),
    AllowedProgram::new(&["trap"], AllowedUse::Any).starting(StartedBy::Arguments(trapped_line)),
    AllowedProgram::new(&SHELLS, AllowedUse::Judged(shell_refusal))
        .starting(StartedBy::Arguments(shell_start)),
    AllowedProgram::new(&["source", "."], AllowedUse::Judged(sourced_refusal))
        .starting(StartedBy::Arguments(sourced_script)),
    AllowedProgram::new(&["python3"], AllowedUse::Judged(python_refusal))
        .starting(StartedBy::Arguments(python_start)),
    AllowedProgram::new(&CHANGE_FILES, AllowedUse::Judged(place_refusal)),
    AllowedProgram::new(&["git"], AllowedUse::Judged(git_refusal)),
    AllowedProgram::new(&["make"], AllowedUse::Judged(make_refusal)),
    AllowedProgram::new(&[PROGRAM], AllowedUse::Judged(helper_refusal)),
    AllowedProgram::new(&["kill"], AllowedUse::Judged(kill_refusal)),
];

/// What to run in the place of a program that is not in the table, the uses of a program with a word of their own
/// before its others.
pub(crate) const REFUSED_PROGRAMS: [RefusedProgram; 9] = [
    RefusedProgram::new(&["cargo"], &["check"], MSG_CARGO_CHECK),
    RefusedProgram::new(&["cargo"], &["fmt"], MSG_CARGO_FORMAT),
    RefusedProgram::new(&["cargo"], &["tree", "metadata"], MSG_CARGO_TREE),
    RefusedProgram::new(&["cargo", "rustc"], &[], MSG_CARGO),
    RefusedProgram::new(&["rustfmt"], &[], MSG_CARGO_FORMAT),
    RefusedProgram::new(
        &[
            "node",
            "npm",
            "npx",
            "tsc",
            "eslint",
            "prettier",
            "vite",
            "playwright",
        ],
        &[],
        MSG_PAGE_TOOL,
    ),
    RefusedProgram::new(&["pgrep", "pkill", "killall"], &[], MSG_PGREP),
    RefusedProgram::new(
        &["open", "osascript", "afplay", "say", "qlmanage"],
        &[],
        MSG_OPENS_WINDOW,
    ),
    RefusedProgram::new(
        &[
            "perl", "ruby", "tclsh", "expect", "swift", "php", "lua", "deno", "bun", "python",
        ],
        &[],
        MSG_OTHER_LANGUAGE,
    ),
];
/// The scripts that a target alone runs, with that target.
pub(crate) const REFUSED_SCRIPTS: [RefusedProgram; 1] =
    [RefusedProgram::new(&["commit.sh"], &[], MSG_COMMIT_FORM)];

/// The folders whose programs are the system's and those installed beside it.
pub(crate) const SYSTEM_FOLDERS: [&str; 6] = [
    "/bin",
    "/usr/bin",
    "/sbin",
    "/usr/sbin",
    "/usr/local/bin",
    "/opt/homebrew/bin",
];

pub(crate) const OPTION_START: char = '-';
pub(crate) const XARGS_VALUE_OPTIONS: [&str; 8] = ["-E", "-I", "-J", "-L", "-n", "-P", "-R", "-s"];
/// The letters with which `command` says what a name is.
pub(crate) const ASKING_LETTERS: [char; 2] = ['v', 'V'];
/// What `find` runs a command after, and what ends that command.
pub(crate) const FOUND_COMMANDS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];
pub(crate) const FOUND_COMMAND_ENDS: [&str; 2] = [";", "+"];

pub(crate) const SHELL_VALUE_OPTIONS: [&str; 2] = ["-o", "-O"];
/// The letter of the option that hands a shell a line, and that of the one with which it only checks a script's syntax.
pub(crate) const LINE_LETTER: char = 'c';
pub(crate) const SYNTAX_LETTER: char = 'n';
pub(crate) const SHELL_ENDING: &str = "sh";

pub(crate) const PYTHON_VALUE_OPTIONS: [&str; 2] = ["-W", "-X"];
/// The options that hand Python its code in another way than as a script.
pub(crate) const PYTHON_INLINE_OPTION: &str = "-c";
pub(crate) const PYTHON_MODULE_OPTION: &str = "-m";
/// The options with which Python only says what it is.
pub(crate) const PYTHON_ASKING_OPTIONS: [&str; 4] = ["--version", "-V", "--help", "-h"];

pub(crate) const AWK_VALUE_OPTIONS: [&str; 2] = ["-F", "-v"];
pub(crate) const AWK_FILE_OPTION: &str = "-f";
/// The function with which awk runs a command.
pub(crate) const AWK_SYSTEM: &str = "system";

/// The programs whose first argument that is no option is a pattern or a program, and no file.
pub(crate) const PATTERN_FIRST: [&str; 5] = ["awk", "grep", "jq", "rg", "sed"];

/// The program that changes nothing at the paths it is given but the last.
pub(crate) const COPIER: &str = "cp";
/// The start of the folders that Claude's own tools write in.
pub(crate) const TOOL_FOLDERS: [&str; 2] = ["/private/tmp/claude", "/tmp/claude"];

/// The subcommands of the helper that only read, beside those that read the code.
pub(crate) const READING_SUBCOMMANDS: [&str; 8] = [
    CHECK_SHELL_COMMAND,
    CHECK_STALE_BUILD,
    CHECK_STYLE,
    CHECK_TEST_NAMES,
    EXPLAIN,
    PASSED,
    SHOW_LANE,
    SHOW_TIMES,
];

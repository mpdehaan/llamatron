// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of the shell-command hook: the commands that run in a call of their own, what may follow them, what marks
//! a write, the commands refused anywhere on a line, and the keys of what Claude Code hands a hook and reads back from
//! it.

use crate::shell_command::{ForbiddenCommand, Program, RefusedWhen};
use crate::text::{
    MSG_CARGO, MSG_CARGO_FORMAT, MSG_COMMIT_FORM, MSG_GIT_ADD, MSG_GIT_PUSH, MSG_GIT_RESET,
    MSG_GIT_RM, MSG_GIT_STASH, MSG_GIT_UNDO, MSG_PGREP, MSG_PYTHON_INLINE,
};

/// The commands refused anywhere on a line: a program, the word among its options or first after them that makes it the
/// command, when it is refused, and why.
pub(crate) const FORBIDDEN: [ForbiddenCommand; 15] = [
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("add"),
        RefusedWhen::OutsideRebase,
        MSG_GIT_ADD,
    ),
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("commit"),
        RefusedWhen::Always,
        MSG_COMMIT_FORM,
    ),
    ForbiddenCommand::new(GIT_PROGRAM, Some("push"), RefusedWhen::Always, MSG_GIT_PUSH),
    ForbiddenCommand::new(GIT_PROGRAM, Some("rm"), RefusedWhen::Always, MSG_GIT_RM),
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("reset"),
        RefusedWhen::Always,
        MSG_GIT_RESET,
    ),
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("stash"),
        RefusedWhen::Always,
        MSG_GIT_STASH,
    ),
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("restore"),
        RefusedWhen::Always,
        MSG_GIT_UNDO,
    ),
    ForbiddenCommand::new(
        GIT_PROGRAM,
        Some("checkout"),
        RefusedWhen::GivenAFile,
        MSG_GIT_UNDO,
    ),
    ForbiddenCommand::new(
        CARGO_PROGRAM,
        Some("build"),
        RefusedWhen::OutsideATrial,
        MSG_CARGO,
    ),
    ForbiddenCommand::new(
        CARGO_PROGRAM,
        Some("test"),
        RefusedWhen::OutsideATrial,
        MSG_CARGO,
    ),
    ForbiddenCommand::new(
        CARGO_PROGRAM,
        Some("nextest"),
        RefusedWhen::OutsideATrial,
        MSG_CARGO,
    ),
    ForbiddenCommand::new(
        CARGO_PROGRAM,
        Some("clippy"),
        RefusedWhen::OutsideATrial,
        MSG_CARGO,
    ),
    ForbiddenCommand::new(
        CARGO_PROGRAM,
        Some("fmt"),
        RefusedWhen::OutsideATrial,
        MSG_CARGO_FORMAT,
    ),
    ForbiddenCommand::new(
        Program::new(PYTHON3, &VALUE_OPTIONS),
        Some("-c"),
        RefusedWhen::Always,
        MSG_PYTHON_INLINE,
    ),
    ForbiddenCommand::new(
        Program::new("pgrep", &[]),
        None,
        RefusedWhen::Always,
        MSG_PGREP,
    ),
];
/// git as the forbidden commands read it, and its options before its command that take the word after them as their
/// value: the folder it works in, a setting, the repository's folders, and where names and settings come from.
const GIT_PROGRAM: Program = Program::new(GIT, &GIT_VALUE_OPTIONS);
pub(crate) const GIT_VALUE_OPTIONS: [&str; 7] = [
    FOLDER_OPTION,
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--config-env",
    "--attr-source",
];
/// cargo as the forbidden commands read it, its option that names the crate it works on, and what the path of a
/// trial's own crate contains, which cargo builds in a build folder of its own.
const CARGO_PROGRAM: Program =
    Program::new("cargo", &[MANIFEST_OPTION, FOLDER_OPTION, "--config", "-Z"]);
pub(crate) const MANIFEST_OPTION: &str = "--manifest-path";
pub(crate) const TRIAL_FOLDERS: [&str; 2] = ["/scratch/trials/", "/scratch/throwaway/"];
/// The program asked where a path is in a repository's git folder, and the folders a rebase leaves there while it is
/// stopped.
pub(crate) const GIT: &str = "git";
pub(crate) const GIT_PATH: [&str; 2] = ["rev-parse", "--git-path"];
pub(crate) const REBASE_FOLDERS: [&str; 2] = ["rebase-merge", "rebase-apply"];
/// The start of an option, and the option naming the folder a program works in, skipped with that folder.
pub(crate) const OPTION_START: char = '-';
pub(crate) const FOLDER_OPTION: &str = "-C";
/// The words a program or an option is read with: itself and the word after it, such as `-C` and its folder.
pub(crate) const WORD_AND_NEXT: usize = 2;
/// The commands that print, refused when they write into any file.
pub(crate) const PRINTERS: [&str; 2] = ["echo", "printf"];
/// The commands a build, the check and a push are, whose failure no other command may hide.
pub(crate) const ALONE: [&str; 8] = [
    "llamatron-helper run",
    "make build",
    "make check",
    "make push",
    "make -f Makefile.dev build",
    "make -f Makefile.dev check",
    "make -f Makefile.dev push",
    "make -f Makefile.dev unused-code-scan",
];
/// The script that the commit target runs, never typed; the target with its makefile; what starts a call of it, alone or
/// with the option that names the copy of the repository to commit in; and the marks no such call may contain, its
/// heredoc's body apart: what a shell puts something else in the place of (a command's output, a variable, the files a
/// pattern matches), what joins another command to it, and what sends its input or its output to a file.
pub(crate) const COMMIT_SCRIPT: &str = "commit.sh";
pub(crate) const COMMIT_TARGET: &str = "-f Makefile.dev commit ";
pub(crate) const COMMIT_FILES: &str = "-f Makefile.dev commit FILES=";
pub(crate) const MAKE_CALL: &str = "make ";
pub(crate) const MAKE_IN_FOLDER: &str = "make -C ";
/// The call that commits rule files alone, its message read from a heredoc on standard input (`CLAUDE.md`, "The check,
/// commits and pushes"); and the rule files: `CLAUDE.md` and every file under `.claude/` but the two references that
/// change in the commits of the scripts and keys they describe (`CLAUDE.md`, "The rules").
pub(crate) const RULE_COMMIT_CALL: &str = "git commit -F - --";
pub(crate) const RULE_FILE: &str = "CLAUDE.md";
pub(crate) const RULE_FOLDER: &str = ".claude/";
pub(crate) const NOT_RULE_FILES: [&str; 2] = [
    ".claude/reference/COMMANDS.md",
    ".claude/reference/KEYMAP.md",
];
pub(crate) const NOT_IN_A_COMMIT: [char; 13] = [
    '$', '`', '*', '?', '[', '{', '~', ';', '&', '|', '<', '>', '\n',
];
/// The separators after which another command runs even where one of them failed, none of which may follow it (2072);
/// the one after which it runs only where it passed, which may; and the pipe, which may follow all but the check (CHK1).
pub(crate) const FOLLOWERS: [&str; 2] = [";", "||"];
pub(crate) const ONCE_PASSED: &str = "&&";
pub(crate) const PIPE: &str = "|";
/// The commands the check is, whose output is never piped (CHK1).
pub(crate) const THE_CHECK: [&str; 3] = [
    "llamatron-helper run",
    "make check",
    "make -f Makefile.dev check",
];
/// The characters that separate one command from the next, or from the parentheses or backquotes it is in, the shell a
/// script is handed to, and the sign of a variable set for one command, such as `PATH=...`, before which a command
/// still starts.
pub(crate) const COMMAND_BREAKS: [char; 7] =
    [';', '&', '|', GROUP_START, GROUP_END, BACKQUOTE, '\n'];
pub(crate) const SHELL: &str = "sh";
pub(crate) const ASSIGNMENT: char = '=';
/// A heredoc, whose body is text handed to the command, never commands; the character after its mark that makes it a
/// here-string, which has no body; and the mark before its terminator that lets the terminator's line start with tabs.
pub(crate) const HEREDOC: &str = "<<";
pub(crate) const HERE_STRING: char = '<';
pub(crate) const TABS_ALLOWED: char = '-';
/// A redirect into a file; what joins the output and the errors in one, before or after it (`&>`, `>&`); the marks that
/// may stand between it and its target, the last two writing over a file that is there (`>|`, `>!`); the word after
/// `>&` that closes a descriptor; and the targets that are no file.
pub(crate) const REDIRECT: char = '>';
pub(crate) const BOTH_OUTPUTS: char = '&';
pub(crate) const REDIRECT_MARKS: [char; 3] = [BOTH_OUTPUTS, '|', '!'];
pub(crate) const CLOSED_DESCRIPTOR: &str = "-";
pub(crate) const NOT_FILES: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];
/// The characters that end a redirect's target.
pub(crate) const TARGET_ENDS: [char; 7] = [';', '&', '|', '<', '>', ' ', '\n'];
/// The command that copies what it reads into a file, and its option to add to the file.
pub(crate) const TEE: &str = "tee";
pub(crate) const TEE_APPEND: &str = "-a";
/// The editors that change a file in place with `-i`.
pub(crate) const IN_PLACE_EDITORS: [&str; 2] = ["sed", "perl"];
pub(crate) const IN_PLACE_OPTION: char = 'i';
/// The interpreters a script runs in, the options that hand them an inline one, and what such a script writes files
/// with.
pub(crate) const INTERPRETERS: [&str; 4] = ["python", PYTHON3, ".venv/bin/python", "perl"];
pub(crate) const PYTHON3: &str = "python3";
pub(crate) const INLINE_OPTIONS: [&str; 2] = ["-c", "-e"];
/// The options with which an interpreter only prints what it is and runs no script, and those that take the word after
/// them as their value.
pub(crate) const READ_ONLY_OPTIONS: [&str; 4] = ["--version", "-V", "--help", "-h"];
pub(crate) const VALUE_OPTIONS: [&str; 2] = ["-W", "-X"];
/// The folder of a copy's scratch folder that holds the saved scripts, the only scripts an interpreter may run.
pub(crate) const SCRIPTS: &str = "scripts";
pub(crate) const WRITES: [&str; 8] = [
    "write_text",
    "write_bytes",
    ".write(",
    "open(",
    "os.remove",
    "shutil.",
    "unlink(",
    "print {",
];
/// The quotes a command's words may be in, and the escape outside single quotes.
pub(crate) const SINGLE_QUOTE: char = '\'';
pub(crate) const DOUBLE_QUOTE: char = '"';
pub(crate) const ESCAPE: char = '\\';
/// The start and the end of a group of commands; the sign before a group that makes it a command substitution; the
/// character that starts and ends one written the other way; and the mark that is in a line in a substitution's place,
/// which Unicode reserves for something put in a text.
pub(crate) const GROUP_START: char = '(';
pub(crate) const GROUP_END: char = ')';
pub(crate) const VARIABLE: char = '$';
pub(crate) const BACKQUOTE: char = '`';
pub(crate) const SUBSTITUTED: char = '\u{FFFC}';
/// The folder under the top folder, ignored by git, where the project's tools and Claude keep their temporary files:
/// the one place inside the repository a command may write into.
pub(crate) const SCRATCH: &str = "scratch";
/// The scratch folder's folder of worktrees: each is a copy of the repository, written only outside its own scratch.
pub(crate) const WORKTREES: &str = "worktrees";
/// The file in the main checkout's scratch folder that names the open lane.
pub(crate) const OPEN_LANE_FILE: &str = "open_lane";
/// The command that changes the folder the commands after it run in.
pub(crate) const CHANGE_FOLDER: &str = "cd";
/// The start of a path in the home folder, and the variable that names it.
pub(crate) const HOME_START: &str = "~/";
pub(crate) const HOME: &str = "HOME";
/// The keys of what Claude Code hands the hook, and of its answer that refuses a command.
pub(crate) const TOOL_INPUT: &str = "tool_input";
pub(crate) const COMMAND: &str = "command";
pub(crate) const FOLDER: &str = "cwd";
pub(crate) const OUTPUT: &str = "hookSpecificOutput";
pub(crate) const EVENT: &str = "hookEventName";
pub(crate) const PRE_TOOL_USE: &str = "PreToolUse";
pub(crate) const DECISION: &str = "permissionDecision";
pub(crate) const REASON: &str = "permissionDecisionReason";
pub(crate) const DENY: &str = "deny";
/// The keys of what Claude Code hands a Stop hook and of its answer that keeps the turn going.
pub(crate) const REFUSED_ALREADY: &str = "stop_hook_active";
pub(crate) const STOP_DECISION: &str = "decision";
pub(crate) const STOP_REASON: &str = "reason";
pub(crate) const BLOCK: &str = "block";

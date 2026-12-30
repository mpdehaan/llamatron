// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names by which a trial's files start a program, and what cargo may be asked to do with a trial.

pub(super) const TRIAL_FOLDERS: [&str; 2] = ["scratch/trials", "scratch/throwaway"];
pub(super) const CARGO_COMMANDS: [&str; 4] = ["build", "check", "run", "test"];
/// The option that sets what cargo starts, and the one after which the words are the trial's own.
pub(super) const CONFIG_OPTION: &str = "--config";
pub(super) const OWN_WORDS: &str = "--";

pub(super) const PROCESS: &str = "process";
/// What the standard library's module of processes has that starts none.
pub(super) const OWN_PROCESS: [&str; 7] = [
    "Child",
    "ExitCode",
    "ExitStatus",
    "Termination",
    "abort",
    "exit",
    "id",
];
/// The functions of the operating system that start a program.
pub(super) const SYSTEM_CALLS: [&str; 12] = [
    "execl",
    "execle",
    "execlp",
    "execv",
    "execve",
    "execvp",
    "fork",
    "forkpty",
    "popen",
    "posix_spawn",
    "posix_spawnp",
    "vfork",
];
/// The libraries that start a program.
pub(super) const STARTING_LIBRARIES: [&str; 13] = [
    "async_process",
    "chromiumoxide",
    "cmd_lib",
    "command_group",
    "devx_cmd",
    "duct",
    "fantoccini",
    "headless_chrome",
    "playwright",
    "portable_pty",
    "run_script",
    "subprocess",
    "xshell",
];
pub(super) const PAGE_SUFFIXES: [&str; 8] = [
    ".js", ".mjs", ".cjs", ".jsx", ".ts", ".mts", ".tsx", ".html",
];
/// The words with which a page's file starts a program or a browser.
pub(super) const PAGE_STARTS: [&str; 9] = [
    "child_process",
    "cross-spawn",
    "execa",
    "shelljs",
    "Bun.spawn",
    "Deno.Command",
    "playwright",
    "puppeteer",
    "webdriver",
];

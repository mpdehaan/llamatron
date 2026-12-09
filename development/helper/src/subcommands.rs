// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's subcommands in one table: each its name, its arguments as its help shows them, what it does, and what
//! runs it with the arguments after its name. The usage and every subcommand's help are drawn from it.

use std::path::Path;
use std::process::{Command, ExitCode};

use llamatron_checks::{
    import_groups, lint_limits, named_values, object_privacy, page_drawing, retired_names,
    shared_keys, touched_functions, unused_items,
};
use llamatron_exporters::constants::export_kinds;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::{commands, scripts, subcommands};
use crate::explore::{explore, keymap};
use crate::shots::{screenshots, shot_changes};
use crate::steps::{play_set, screens_of_set, wav_of_set};
use crate::text::{
    MSG_BUMP, MSG_BUMP_ARGUMENTS, MSG_CHECK_BEFORE_COMMIT, MSG_CHECK_IMPORT_GROUPS,
    MSG_CHECK_LINT_LIMITS, MSG_CHECK_LINT_LIMITS_ARGUMENTS, MSG_CHECK_NAMED_VALUES,
    MSG_CHECK_NAMED_VALUES_ARGUMENTS, MSG_CHECK_OBJECT_PRIVACY, MSG_CHECK_PAGE_DRAWING,
    MSG_CHECK_PAGE_DRAWING_ARGUMENTS, MSG_CHECK_RETIRED_NAMES, MSG_CHECK_SCREENS,
    MSG_CHECK_SCREENS_ARGUMENTS, MSG_CHECK_SHARED_KEYS, MSG_CHECK_TOUCHED_FUNCTIONS,
    MSG_CHECK_UNUSED_ITEMS, MSG_CLEAN, MSG_COMMIT, MSG_COMMIT_ARGUMENTS, MSG_COMPARE_ALL,
    MSG_COMPARE_ARGUMENTS, MSG_COMPARE_SCREENS_ARGUMENTS, MSG_COMPARE_STEP, MSG_EXPORT,
    MSG_EXPORT_ARGUMENTS, MSG_FILES_ARGUMENTS, MSG_GENERATE_DIAGRAMS,
    MSG_GENERATE_DIAGRAMS_ARGUMENTS, MSG_GENERATE_DOCS, MSG_GENERATE_KEYMAP,
    MSG_GENERATE_KEYMAP_ARGUMENTS, MSG_GENERATE_SCREENSHOTS, MSG_GENERATE_SCREENSHOTS_ARGUMENTS,
    MSG_HOOK, MSG_HOOK_ARGUMENTS, MSG_INSTALL_TOOLS, MSG_INSTALL_TOOLS_ARGUMENTS, MSG_NO_ARGUMENTS,
    MSG_PLAY, MSG_PLAY_ARGUMENTS, MSG_PRUNE_BUILDS, MSG_PRUNE_BUILDS_ARGUMENTS, MSG_PUBLISH_DOCS,
    MSG_SCRIPT_NOT_STARTED, MSG_SERVE, MSG_SHOW_DOCS, MSG_SHOW_DOCS_ARGUMENTS, MSG_SHOW_HEADROOM,
    MSG_SHOW_HEADROOM_ARGUMENTS, MSG_SHOW_LOC, MSG_SHOW_SCREEN, MSG_SHOW_SCREENSHOT_CHANGES,
    MSG_SHOW_SCREENSHOT_CHANGES_ARGUMENTS, MSG_SHOW_SCREEN_ARGUMENTS, MSG_SHOW_STEP,
    MSG_SHOW_STEP_ARGUMENTS,
};
use crate::workspace::EXAMPLES;
use crate::{headroom, serve, show_step};

/// A code reader's run: the arguments given, and the report it adds a line to for each finding.
type Reader = fn(&[String], &mut Vec<String>) -> ExitCode;

/// What a subcommand runs: a function of the helper's own, a code reader, or a script that still does the work.
enum Action {
    Function(fn(&[String]) -> ExitCode),
    Reader(Reader),
    Script(&'static [&'static str]),
}

/// Whether a subcommand runs the program, and so needs the helper built from the code as it stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Build {
    Current,
    Any,
}

/// One subcommand of the helper.
pub(crate) struct Subcommand {
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    action: Action,
    build: Build,
}

impl Subcommand {
    /// A subcommand that runs the program, through a function of the helper's own.
    const fn program(
        name: &'static str,
        arguments: &'static str,
        description: &'static str,
        run: fn(&[String]) -> ExitCode,
    ) -> Subcommand {
        Subcommand {
            name,
            arguments,
            description,
            action: Action::Function(run),
            build: Build::Current,
        }
    }

    /// A subcommand that reads the code with one of the checks' readers, printing each finding on a line.
    const fn reader(
        name: &'static str,
        arguments: &'static str,
        description: &'static str,
        run: Reader,
    ) -> Subcommand {
        Subcommand {
            name,
            arguments,
            description,
            action: Action::Reader(run),
            build: Build::Any,
        }
    }

    /// A subcommand that runs a script, the subcommand's arguments put after its command.
    const fn script(
        name: &'static str,
        arguments: &'static str,
        description: &'static str,
        command: &'static [&'static str],
    ) -> Subcommand {
        Subcommand {
            name,
            arguments,
            description,
            action: Action::Script(command),
            build: Build::Any,
        }
    }

    /// The subcommand of a name, or none.
    pub(crate) fn named(name: &str) -> Option<&'static Subcommand> {
        SUBCOMMANDS
            .iter()
            .find(|subcommand| subcommand.name == name)
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn arguments(&self) -> &'static str {
        self.arguments
    }

    pub(crate) fn description(&self) -> &'static str {
        self.description
    }

    pub(crate) fn build(&self) -> Build {
        self.build
    }

    /// Run the subcommand with the arguments after its name.
    pub(crate) fn run(&self, arguments: &[String]) -> ExitCode {
        match self.action {
            Action::Function(run) => run(arguments),
            Action::Reader(run) => print_reading(run, arguments),
            Action::Script(command) => run_script(command, arguments),
        }
    }
}

/// Every subcommand, in the order the usage lists them.
pub(crate) static SUBCOMMANDS: &[Subcommand] = &[
    Subcommand::script(
        subcommands::CHECK_BEFORE_COMMIT,
        MSG_NO_ARGUMENTS,
        MSG_CHECK_BEFORE_COMMIT,
        &scripts::CHECK_BEFORE_COMMIT,
    ),
    Subcommand::reader(
        subcommands::CHECK_IMPORT_GROUPS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_IMPORT_GROUPS,
        import_groups::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_LINT_LIMITS,
        MSG_CHECK_LINT_LIMITS_ARGUMENTS,
        MSG_CHECK_LINT_LIMITS,
        lint_limits::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_NAMED_VALUES,
        MSG_CHECK_NAMED_VALUES_ARGUMENTS,
        MSG_CHECK_NAMED_VALUES,
        named_values::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_OBJECT_PRIVACY,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_OBJECT_PRIVACY,
        object_privacy::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_PAGE_DRAWING,
        MSG_CHECK_PAGE_DRAWING_ARGUMENTS,
        MSG_CHECK_PAGE_DRAWING,
        page_drawing::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_RETIRED_NAMES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_RETIRED_NAMES,
        retired_names::run,
    ),
    Subcommand::program(
        subcommands::CHECK_SCREENS,
        MSG_CHECK_SCREENS_ARGUMENTS,
        MSG_CHECK_SCREENS,
        check_screens,
    ),
    Subcommand::reader(
        subcommands::CHECK_SHARED_KEYS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SHARED_KEYS,
        shared_keys::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_TOUCHED_FUNCTIONS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_TOUCHED_FUNCTIONS,
        touched_functions::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_UNUSED_ITEMS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_UNUSED_ITEMS,
        unused_items::run,
    ),
    Subcommand::script(
        subcommands::COMPARE_LOAD,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_LOAD,
    ),
    Subcommand::script(
        subcommands::COMPARE_LAYOUT,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_LAYOUT,
    ),
    Subcommand::script(
        subcommands::COMPARE_MIGRATE,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_MIGRATE,
    ),
    Subcommand::script(
        subcommands::COMPARE_SAVE,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_SAVE,
    ),
    Subcommand::script(
        subcommands::COMPARE_EDITS,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_EDITS,
    ),
    Subcommand::script(
        subcommands::COMPARE_PATTERN_EDITS,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_PATTERN_EDITS,
    ),
    Subcommand::script(
        subcommands::COMPARE_RENDER,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_RENDER,
    ),
    Subcommand::script(
        subcommands::COMPARE_TIMELINE,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_TIMELINE,
    ),
    Subcommand::script(
        subcommands::COMPARE_PLAYER,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_PLAYER,
    ),
    Subcommand::script(
        subcommands::COMPARE_MIDI,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_MIDI,
    ),
    Subcommand::script(
        subcommands::COMPARE_LIVE,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_LIVE,
    ),
    Subcommand::script(
        subcommands::COMPARE_IMPORT,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_IMPORT,
    ),
    Subcommand::script(
        subcommands::COMPARE_WAV,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_WAV,
    ),
    Subcommand::script(
        subcommands::COMPARE_SCREENS,
        MSG_COMPARE_SCREENS_ARGUMENTS,
        MSG_COMPARE_STEP,
        &scripts::COMPARE_SCREENS,
    ),
    Subcommand::program(
        subcommands::COMPARE_ALL,
        MSG_NO_ARGUMENTS,
        MSG_COMPARE_ALL,
        compare_all,
    ),
    Subcommand::script(
        subcommands::GENERATE_DIAGRAMS,
        MSG_GENERATE_DIAGRAMS_ARGUMENTS,
        MSG_GENERATE_DIAGRAMS,
        &scripts::GENERATE_DIAGRAMS,
    ),
    Subcommand::script(
        subcommands::GENERATE_DOCS,
        MSG_NO_ARGUMENTS,
        MSG_GENERATE_DOCS,
        &scripts::GENERATE_DOCS,
    ),
    Subcommand::program(
        subcommands::GENERATE_KEYMAP,
        MSG_GENERATE_KEYMAP_ARGUMENTS,
        MSG_GENERATE_KEYMAP,
        generate_keymap,
    ),
    Subcommand::program(
        subcommands::GENERATE_SCREENSHOTS,
        MSG_GENERATE_SCREENSHOTS_ARGUMENTS,
        MSG_GENERATE_SCREENSHOTS,
        generate_screenshots,
    ),
    Subcommand::script(
        subcommands::SHOW_DOCS,
        MSG_SHOW_DOCS_ARGUMENTS,
        MSG_SHOW_DOCS,
        &scripts::SHOW_DOCS,
    ),
    Subcommand::program(
        subcommands::SHOW_HEADROOM,
        MSG_SHOW_HEADROOM_ARGUMENTS,
        MSG_SHOW_HEADROOM,
        show_headroom,
    ),
    Subcommand::script(
        subcommands::SHOW_LOC,
        MSG_NO_ARGUMENTS,
        MSG_SHOW_LOC,
        &scripts::SHOW_LOC,
    ),
    Subcommand::program(
        subcommands::SHOW_SCREEN,
        MSG_SHOW_SCREEN_ARGUMENTS,
        MSG_SHOW_SCREEN,
        show_screen,
    ),
    Subcommand::program(
        subcommands::SHOW_SCREENSHOT_CHANGES,
        MSG_SHOW_SCREENSHOT_CHANGES_ARGUMENTS,
        MSG_SHOW_SCREENSHOT_CHANGES,
        show_screenshot_changes,
    ),
    Subcommand::program(
        subcommands::SHOW_STEP,
        MSG_SHOW_STEP_ARGUMENTS,
        MSG_SHOW_STEP,
        show_step,
    ),
    Subcommand::script(
        subcommands::BUMP,
        MSG_BUMP_ARGUMENTS,
        MSG_BUMP,
        &scripts::BUMP,
    ),
    Subcommand::script(
        subcommands::CLEAN,
        MSG_NO_ARGUMENTS,
        MSG_CLEAN,
        &scripts::CLEAN,
    ),
    Subcommand::script(
        subcommands::COMMIT,
        MSG_COMMIT_ARGUMENTS,
        MSG_COMMIT,
        &scripts::COMMIT,
    ),
    Subcommand::program(
        subcommands::EXPORT,
        MSG_EXPORT_ARGUMENTS,
        MSG_EXPORT,
        export,
    ),
    Subcommand::script(
        subcommands::HOOK,
        MSG_HOOK_ARGUMENTS,
        MSG_HOOK,
        &scripts::HOOK,
    ),
    Subcommand::script(
        subcommands::INSTALL_TOOLS,
        MSG_INSTALL_TOOLS_ARGUMENTS,
        MSG_INSTALL_TOOLS,
        &scripts::INSTALL_TOOLS,
    ),
    Subcommand::program(subcommands::PLAY_SET, MSG_PLAY_ARGUMENTS, MSG_PLAY, play),
    Subcommand::script(
        subcommands::PRUNE_BUILDS,
        MSG_PRUNE_BUILDS_ARGUMENTS,
        MSG_PRUNE_BUILDS,
        &scripts::PRUNE_BUILDS,
    ),
    Subcommand::script(
        subcommands::PUBLISH_DOCS,
        MSG_NO_ARGUMENTS,
        MSG_PUBLISH_DOCS,
        &scripts::PUBLISH_DOCS,
    ),
    Subcommand::program(subcommands::SERVE, MSG_NO_ARGUMENTS, MSG_SERVE, serve),
];

/// The sets the screens' test and the key map walk, which together hold every kind of page.
const WALKED_SETS: [&str; 5] = [
    "examples/learning/15_complex_gifts_chain.yml",
    "examples/learning/06_chord_progression_generator.yml",
    "examples/learning/21_guitarify.yml",
    "examples/by_genre/electronic/minimal_techno.yml",
    "src/tests/data/pages/kits.yml",
];
/// Where the key map is written, the option that writes it elsewhere, and the one that walks every example.
const KEYMAP_FILE: &str = ".claude/reference/KEYMAP.md";
const OUT_OPTION: &str = "--out";
const ALL_OPTION: &str = "--all";
const SET_SUFFIX: &str = ".yml";
const SET_JOIN: &str = ",";
/// What the helper exits with when a script cannot be started.
const NOT_STARTED: u8 = 127;

/// A reader run on the arguments, each finding printed on a line, and the reader's own exit code.
fn print_reading(reader: Reader, arguments: &[String]) -> ExitCode {
    let mut report = Vec::new();
    let code = reader(arguments, &mut report);
    for line in &report {
        println!("{line}");
    }
    code
}

/// A script run from the top folder with the arguments after its command, and the script's own exit code.
fn run_script(command: &[&str], arguments: &[String]) -> ExitCode {
    let Some((program, given)) = command.split_first() else {
        return ExitCode::from(NOT_STARTED);
    };
    let status = Command::new(program).args(given).args(arguments).status();
    let Ok(status) = status else {
        let shown = command.join(" ");
        eprintln!(
            "{}",
            named(
                MSG_SCRIPT_NOT_STARTED,
                &[(fill::COMMAND, shown.as_str().into())]
            )
        );
        return ExitCode::from(NOT_STARTED);
    };
    status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from)
}

/// Every comparison in turn, stopping at the first that fails.
fn compare_all(arguments: &[String]) -> ExitCode {
    for comparison in &scripts::EVERY_COMPARISON {
        let code = run_script(comparison, arguments);
        if code != ExitCode::SUCCESS {
            return code;
        }
    }
    ExitCode::SUCCESS
}

/// The sets named, every example with --all, or else the walked sets, joined as the walk reads them.
fn chosen_sets(arguments: &[String]) -> String {
    if arguments.iter().any(|argument| argument == ALL_OPTION) {
        let mut sets = Vec::new();
        every_set_under(Path::new(EXAMPLES), &mut sets);
        sets.sort();
        return sets.join(SET_JOIN);
    }
    if arguments.is_empty() {
        return WALKED_SETS.join(SET_JOIN);
    }
    arguments.join(SET_JOIN)
}

/// Every set file under a folder and the folders in it.
fn every_set_under(folder: &Path, sets: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            every_set_under(&path, sets);
        } else if path.to_string_lossy().ends_with(SET_SUFFIX) {
            sets.push(path.to_string_lossy().to_string());
        }
    }
}

/// The arguments as the step functions read them: the step's word first, then the subcommand's own.
fn as_step(word: &str, arguments: &[String]) -> Vec<String> {
    std::iter::once(word.to_string())
        .chain(arguments.iter().cloned())
        .collect()
}

fn check_screens(arguments: &[String]) -> ExitCode {
    explore(Some(&chosen_sets(arguments)))
}

fn generate_keymap(arguments: &[String]) -> ExitCode {
    let out = arguments.iter().position(|argument| argument == OUT_OPTION);
    let file = out
        .and_then(|place| arguments.get(place + 1))
        .map_or(KEYMAP_FILE, String::as_str);
    keymap(Some(&WALKED_SETS.join(SET_JOIN)), Some(file))
}

fn generate_screenshots(arguments: &[String]) -> ExitCode {
    screenshots(arguments.first().map(String::as_str))
}

fn show_headroom(arguments: &[String]) -> ExitCode {
    headroom::report(arguments);
    ExitCode::SUCCESS
}

fn show_screenshot_changes(arguments: &[String]) -> ExitCode {
    shot_changes(
        arguments.first().map(String::as_str),
        arguments.get(1).map(String::as_str),
    )
}

fn show_screen(arguments: &[String]) -> ExitCode {
    let path = arguments.first().map_or("", String::as_str);
    screens_of_set(path, &as_step(commands::SCREENS, arguments))
}

fn export(arguments: &[String]) -> ExitCode {
    let path = arguments.first().map_or("", String::as_str);
    wav_of_set(path, &as_step(export_kinds::WAV, arguments))
}

fn play(arguments: &[String]) -> ExitCode {
    let path = arguments.first().map_or("", String::as_str);
    play_set(path, &as_step(commands::PLAY, arguments))
}

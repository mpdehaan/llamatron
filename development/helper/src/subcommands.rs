// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's subcommands in one table: each its name, its arguments as its help shows them, what it does, and what
//! runs it with the arguments after its name. The usage and every subcommand's help are drawn from it.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::{
    dead_code, import_groups, lint_limits, main_paths, named_values, object_privacy, page_drawing,
    retired_names, setting_keys, shared_keys, sound_outputs, touched_functions, type_names,
    unused_items,
};
use llamatron_exporters::constants::export_kinds;
use llamatron_model::objects::generators::constants::generators;

use crate::circuit_board::generate_boot_art;
use crate::comparing::compare;
use crate::constants::{commands, subcommands};
use crate::explore::{explore, keymap};
use crate::shots::{screenshots, shot_changes};
use crate::text::{
    MSG_CHECK_DEAD_CODE, MSG_CHECK_DEAD_CODE_ARGUMENTS, MSG_CHECK_IMPORT_GROUPS,
    MSG_CHECK_LINT_LIMITS, MSG_CHECK_LINT_LIMITS_ARGUMENTS, MSG_CHECK_MAIN_PATHS,
    MSG_CHECK_NAMED_VALUES, MSG_CHECK_NAMED_VALUES_ARGUMENTS, MSG_CHECK_OBJECT_PRIVACY,
    MSG_CHECK_PAGE_DRAWING, MSG_CHECK_PAGE_DRAWING_ARGUMENTS, MSG_CHECK_RETIRED_NAMES,
    MSG_CHECK_SCREENS, MSG_CHECK_SCREENS_ARGUMENTS, MSG_CHECK_SETTING_KEYS, MSG_CHECK_SHARED_KEYS,
    MSG_CHECK_SHELL_COMMAND, MSG_CHECK_SOUND_OUTPUTS, MSG_CHECK_STALE_BUILD,
    MSG_CHECK_TOUCHED_FUNCTIONS, MSG_CHECK_TYPE_NAMES, MSG_CHECK_UNUSED_ITEMS, MSG_COMPARE_ALL,
    MSG_COMPARE_ALL_ARGUMENTS, MSG_COMPARE_ARGUMENTS, MSG_COMPARE_STEP, MSG_FILES_ARGUMENTS,
    MSG_GENERATE_BOOT_ART, MSG_GENERATE_BOOT_ART_ARGUMENTS, MSG_GENERATE_KEYMAP,
    MSG_GENERATE_KEYMAP_ARGUMENTS, MSG_GENERATE_SCREENSHOTS, MSG_GENERATE_SCREENSHOTS_ARGUMENTS,
    MSG_NO_ARGUMENTS, MSG_SHOW_HEADROOM, MSG_SHOW_HEADROOM_ARGUMENTS, MSG_SHOW_SCREENSHOT_CHANGES,
    MSG_SHOW_SCREENSHOT_CHANGES_ARGUMENTS, MSG_SHOW_STEP, MSG_SHOW_STEP_ARGUMENTS,
};
use crate::workspace::EXAMPLES;
use crate::{headroom, shell_command, show_step, stale_build};

/// A code reader's run: the arguments given, and the report it adds a line to for each finding.
type Reader = fn(&[String], &mut Vec<String>) -> ExitCode;

/// What a subcommand runs: a function of the helper's own, a code reader, or a comparison step.
enum Action {
    Function(fn(&[String]) -> ExitCode),
    Reader(Reader),
    Comparison(&'static str),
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

    /// A subcommand Claude Code runs as a hook, which runs on any build, since a hook must never stop work because the
    /// tool is older than the code.
    const fn hook(
        name: &'static str,
        description: &'static str,
        run: fn(&[String]) -> ExitCode,
    ) -> Subcommand {
        Subcommand {
            name,
            arguments: "",
            description,
            action: Action::Function(run),
            build: Build::Any,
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

    /// A subcommand that holds llamatron's answers for one step to its recorded ones.
    const fn comparison(name: &'static str, step: &'static str) -> Subcommand {
        Subcommand {
            name,
            arguments: MSG_COMPARE_ARGUMENTS,
            description: MSG_COMPARE_STEP,
            action: Action::Comparison(step),
            build: Build::Current,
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
            Action::Comparison(step) => compare(step, arguments),
        }
    }
}

/// Every subcommand, in the order the usage lists them.
pub(crate) static SUBCOMMANDS: &[Subcommand] = &[
    Subcommand::reader(
        subcommands::CHECK_DEAD_CODE,
        MSG_CHECK_DEAD_CODE_ARGUMENTS,
        MSG_CHECK_DEAD_CODE,
        dead_code::run,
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
        subcommands::CHECK_MAIN_PATHS,
        MSG_NO_ARGUMENTS,
        MSG_CHECK_MAIN_PATHS,
        main_paths::run,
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
        subcommands::CHECK_SETTING_KEYS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SETTING_KEYS,
        setting_keys::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_SHARED_KEYS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SHARED_KEYS,
        shared_keys::run,
    ),
    Subcommand::hook(
        subcommands::CHECK_SHELL_COMMAND,
        MSG_CHECK_SHELL_COMMAND,
        shell_command::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_SOUND_OUTPUTS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SOUND_OUTPUTS,
        sound_outputs::run,
    ),
    Subcommand::hook(
        subcommands::CHECK_STALE_BUILD,
        MSG_CHECK_STALE_BUILD,
        stale_build::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_TOUCHED_FUNCTIONS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_TOUCHED_FUNCTIONS,
        touched_functions::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_TYPE_NAMES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_TYPE_NAMES,
        type_names::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_UNUSED_ITEMS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_UNUSED_ITEMS,
        unused_items::run,
    ),
    Subcommand::comparison(subcommands::COMPARE_LOAD, commands::LOAD),
    Subcommand::comparison(subcommands::COMPARE_LAYOUT, commands::LAYOUT),
    Subcommand::comparison(subcommands::COMPARE_MIGRATE, commands::MIGRATE),
    Subcommand::comparison(subcommands::COMPARE_SAVE, commands::SAVE),
    Subcommand::comparison(subcommands::COMPARE_EDITS, commands::EDITS),
    Subcommand::comparison(subcommands::COMPARE_PATTERN_EDITS, commands::PATTERN_EDITS),
    Subcommand::comparison(subcommands::COMPARE_RENDER, commands::RENDER),
    Subcommand::comparison(subcommands::COMPARE_TIMELINE, commands::TIMELINE),
    Subcommand::comparison(subcommands::COMPARE_PLAYER, generators::PLAYER),
    Subcommand::comparison(subcommands::COMPARE_MIDI, export_kinds::MIDI),
    Subcommand::comparison(subcommands::COMPARE_LIVE, commands::LIVE),
    Subcommand::comparison(subcommands::COMPARE_IMPORT, commands::IMPORT),
    Subcommand::comparison(subcommands::COMPARE_WAV, export_kinds::WAV),
    Subcommand::program(
        subcommands::COMPARE_ALL,
        MSG_COMPARE_ALL_ARGUMENTS,
        MSG_COMPARE_ALL,
        compare_all,
    ),
    Subcommand::program(
        subcommands::GENERATE_BOOT_ART,
        MSG_GENERATE_BOOT_ART_ARGUMENTS,
        MSG_GENERATE_BOOT_ART,
        generate_boot_art,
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
    Subcommand::program(
        subcommands::SHOW_HEADROOM,
        MSG_SHOW_HEADROOM_ARGUMENTS,
        MSG_SHOW_HEADROOM,
        show_headroom,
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
];

/// The sets the screens' test and the key map walk, which together hold every kind of page: a walk goes down a list only
/// while each row is of a kind not seen before, so one set lists each kind of generator.
const WALKED_SETS: [&str; 6] = [
    "examples/learning/15_complex_gifts.yml",
    "examples/learning/14_bolero_swell.yml",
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

/// A reader run on the arguments, each finding printed on a line, and the reader's own exit code.
fn print_reading(reader: Reader, arguments: &[String]) -> ExitCode {
    let mut report = Vec::new();
    let code = reader(arguments, &mut report);
    for line in &report {
        println!("{line}");
    }
    code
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

/// Every comparison step, in the order compare-all and the push run them.
const EVERY_STEP: [&str; 13] = [
    commands::LOAD,
    commands::LAYOUT,
    commands::MIGRATE,
    commands::SAVE,
    commands::EDITS,
    commands::PATTERN_EDITS,
    commands::RENDER,
    commands::TIMELINE,
    generators::PLAYER,
    export_kinds::MIDI,
    commands::LIVE,
    commands::IMPORT,
    export_kinds::WAV,
];

/// Every comparison step in turn, stopping at the first that fails.
fn compare_all(arguments: &[String]) -> ExitCode {
    for step in EVERY_STEP {
        let code = compare(step, arguments);
        if code != ExitCode::SUCCESS {
            return code;
        }
    }
    ExitCode::SUCCESS
}

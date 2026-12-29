// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's subcommands in one table: each its name, its arguments as its help shows them, what it does, and what
//! runs it with the arguments after its name. The usage and every subcommand's help are drawn from it.

use std::process::ExitCode;

use llamatron_checks::command_line::{Action, Build, CommandLine, Function, Subcommand, MISUSED};
use llamatron_checks::{
    bool_parameters, code_forms, code_lines, crate_lines, dead_code, duplicate_functions,
    error_types, import_groups, import_sorting, lint_limits, main_paths, named_values,
    object_privacy, repeated_chains, repeated_closures, repeated_matches, retired_names,
    setting_keys, sound_outputs, touched_functions, type_names, unused_items,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::circuit_board::generate_boot_art;
use crate::comparing::compare;
use crate::constants::{commands, subcommands};
use crate::designs_folder::{commit_designs, pull_designs, push_designs};
use crate::mockup_picture::draw_mockup_picture;
use crate::notices::{check_notices, generate_notices};
use crate::pictures::{show_picture_times, show_pictures};
use crate::record_comparison::compare_window_records;
use crate::records::{record_main, record_window, record_window_for};
use crate::style_checks::{run_side_by_side, Reader, StyleCheck};
use crate::test_plan::{check_test_names, explain, passed, run};
use crate::test_times::{compare_test_times, record_step_time, show_times, time_test};
use crate::text::{
    ERR_HEADROOM_WORD, MSG_CHECK_BOOL_PARAMETERS, MSG_CHECK_CODE_FORMS, MSG_CHECK_CRATE_LINES,
    MSG_CHECK_CRATE_LINES_ARGUMENTS, MSG_CHECK_DEAD_CODE, MSG_CHECK_DEAD_CODE_ARGUMENTS,
    MSG_CHECK_DUPLICATE_FUNCTIONS, MSG_CHECK_ERROR_TYPES, MSG_CHECK_IMPORT_GROUPS,
    MSG_CHECK_LINT_LIMITS, MSG_CHECK_LINT_LIMITS_ARGUMENTS, MSG_CHECK_MAIN_PATHS,
    MSG_CHECK_NAMED_VALUES, MSG_CHECK_NAMED_VALUES_ARGUMENTS, MSG_CHECK_NOTICES,
    MSG_CHECK_OBJECT_PRIVACY, MSG_CHECK_REPEATED_CHAINS, MSG_CHECK_REPEATED_CLOSURES,
    MSG_CHECK_REPEATED_MATCHES, MSG_CHECK_RETIRED_NAMES, MSG_CHECK_SETTING_KEYS,
    MSG_CHECK_SHELL_COMMAND, MSG_CHECK_SOUND_OUTPUTS, MSG_CHECK_STALE_BUILD, MSG_CHECK_STYLE,
    MSG_CHECK_TEST_NAMES, MSG_CHECK_TOUCHED_FUNCTIONS, MSG_CHECK_TYPE_NAMES,
    MSG_CHECK_UNUSED_ITEMS, MSG_CLOSE_LANE_HELP, MSG_COMMIT_DESIGNS, MSG_COMMIT_DESIGNS_ARGUMENTS,
    MSG_COMPARE_ALL, MSG_COMPARE_ALL_ARGUMENTS, MSG_COMPARE_ARGUMENTS, MSG_COMPARE_STEP,
    MSG_COMPARE_TEST_TIMES, MSG_COMPARE_TEST_TIMES_ARGUMENTS, MSG_COMPARE_WINDOW_RECORDS,
    MSG_COUNT_CODE_LINES, MSG_COUNT_CODE_LINES_ARGUMENTS, MSG_DRAW_MOCKUP_PICTURE,
    MSG_DRAW_MOCKUP_PICTURE_ARGUMENTS, MSG_EXPLAIN, MSG_EXPLAIN_ARGUMENTS, MSG_FILES_ARGUMENTS,
    MSG_GENERATE_BOOT_ART, MSG_GENERATE_BOOT_ART_ARGUMENTS, MSG_GENERATE_NOTICES,
    MSG_LANE_ARGUMENTS, MSG_NO_ARGUMENTS, MSG_OPEN_LANE_HELP, MSG_PASSED, MSG_PULL_DESIGNS,
    MSG_PUSH_DESIGNS, MSG_RECORD_MAIN, MSG_RECORD_STEP_TIME, MSG_RECORD_STEP_TIME_ARGUMENTS,
    MSG_RECORD_WINDOW, MSG_RECORD_WINDOW_FOR, MSG_RECORD_WINDOW_FOR_ARGUMENTS, MSG_RUN,
    MSG_RUN_ARGUMENTS, MSG_SHOW_HEADROOM, MSG_SHOW_HEADROOM_ARGUMENTS, MSG_SHOW_PICTURES,
    MSG_SHOW_PICTURES_ARGUMENTS, MSG_SHOW_PICTURE_TIMES, MSG_SHOW_PICTURE_TIMES_ARGUMENTS,
    MSG_SHOW_STEP, MSG_SHOW_STEP_ARGUMENTS, MSG_SHOW_TIMES, MSG_SHOW_TIMES_ARGUMENTS,
    MSG_SORT_RUST_IMPORTS, MSG_SORT_RUST_IMPORTS_ARGUMENTS, MSG_TIME_TEST, MSG_TIME_TEST_ARGUMENTS,
};
use crate::work_lanes::{close_lane, open_lane};
use crate::{headroom, shell_command, show_step, stale_build};

/// What a subcommand runs: a function of the helper's own, a code reader, one that check-style runs too, or a
/// comparison step.
#[derive(Clone, Copy)]
pub(crate) enum HelperAction {
    Function(Function),
    Reader(Reader),
    StyleCheck(StyleCheck),
    Comparison(&'static str),
}

impl Action for HelperAction {
    fn run(&self, arguments: &[String]) -> ExitCode {
        match *self {
            HelperAction::Function(run) => run(arguments),
            HelperAction::Reader(run) => print_reading(run, arguments),
            HelperAction::StyleCheck(check) => print_reading(check.reader, arguments),
            HelperAction::Comparison(step) => compare(step, arguments),
        }
    }
}

/// A subcommand that runs the program, through a function of the helper's own.
const fn program(
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    run: Function,
) -> Subcommand<HelperAction> {
    Subcommand::new(name, arguments, description, HelperAction::Function(run))
}

/// A subcommand Claude Code runs as a hook, which runs on any build, since a hook must never stop work because the
/// tool is older than the code.
const fn hook(
    name: &'static str,
    description: &'static str,
    run: Function,
) -> Subcommand<HelperAction> {
    tool(name, "", description, run)
}

/// A subcommand of the helper's own that runs on any build: it uses none of the program, or builds it itself.
const fn tool(
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    run: Function,
) -> Subcommand<HelperAction> {
    program(name, arguments, description, run).on_any_build()
}

/// A subcommand that reads the code with one of the checks' readers, printing each finding on a line.
const fn reader(
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    run: Reader,
) -> Subcommand<HelperAction> {
    Subcommand::new(name, arguments, description, HelperAction::Reader(run)).on_any_build()
}

/// A code reader that check-style runs over the whole program, beside the others of its kind.
const fn style_check(
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    check: StyleCheck,
) -> Subcommand<HelperAction> {
    Subcommand::new(
        name,
        arguments,
        description,
        HelperAction::StyleCheck(check),
    )
    .on_any_build()
}

/// A subcommand that compares llamatron's answers for one step with its recorded ones.
const fn comparison(name: &'static str, step: &'static str) -> Subcommand<HelperAction> {
    Subcommand::new(
        name,
        MSG_COMPARE_ARGUMENTS,
        MSG_COMPARE_STEP,
        HelperAction::Comparison(step),
    )
}

/// The subcommands that make a record of the window, each of which builds the tests it runs itself.
const RECORDING_WINDOW: [&str; 3] = [
    subcommands::RECORD_MAIN,
    subcommands::RECORD_WINDOW,
    subcommands::RECORD_WINDOW_FOR,
];

/// Whether the subcommand of a name runs the program: each that needs the helper's build current, and each that makes a
/// record of the window.
pub(crate) fn is_running_program(name: &str) -> bool {
    TOOL.subcommand(name).is_some_and(|subcommand| {
        subcommand.build() == Build::Current || RECORDING_WINDOW.contains(&name)
    })
}

/// The helper's command line.
pub(crate) static TOOL: CommandLine<HelperAction> =
    CommandLine::new(subcommands::PROGRAM, subcommands::BUILT_BY, SUBCOMMANDS);

/// Every subcommand, in the order the usage lists them.
static SUBCOMMANDS: &[Subcommand<HelperAction>] = &[
    reader(
        subcommands::CHECK_BOOL_PARAMETERS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_BOOL_PARAMETERS,
        bool_parameters::run,
    ),
    style_check(
        subcommands::CHECK_CODE_FORMS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_CODE_FORMS,
        StyleCheck::new(code_forms::run),
    ),
    style_check(
        subcommands::CHECK_CRATE_LINES,
        MSG_CHECK_CRATE_LINES_ARGUMENTS,
        MSG_CHECK_CRATE_LINES,
        StyleCheck::new(crate_lines::run),
    ),
    reader(
        subcommands::CHECK_DEAD_CODE,
        MSG_CHECK_DEAD_CODE_ARGUMENTS,
        MSG_CHECK_DEAD_CODE,
        dead_code::run,
    ),
    reader(
        subcommands::CHECK_DUPLICATE_FUNCTIONS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_DUPLICATE_FUNCTIONS,
        duplicate_functions::run,
    ),
    style_check(
        subcommands::CHECK_ERROR_TYPES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_ERROR_TYPES,
        StyleCheck::new(error_types::run),
    ),
    style_check(
        subcommands::CHECK_IMPORT_GROUPS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_IMPORT_GROUPS,
        StyleCheck::new(import_groups::run),
    ),
    style_check(
        subcommands::CHECK_LINT_LIMITS,
        MSG_CHECK_LINT_LIMITS_ARGUMENTS,
        MSG_CHECK_LINT_LIMITS,
        StyleCheck::new(lint_limits::run),
    ),
    style_check(
        subcommands::CHECK_MAIN_PATHS,
        MSG_NO_ARGUMENTS,
        MSG_CHECK_MAIN_PATHS,
        StyleCheck::new(main_paths::run),
    ),
    style_check(
        subcommands::CHECK_NAMED_VALUES,
        MSG_CHECK_NAMED_VALUES_ARGUMENTS,
        MSG_CHECK_NAMED_VALUES,
        StyleCheck::with_arguments(named_values::run, &[named_values::EVERYTHING]),
    ),
    style_check(
        subcommands::CHECK_NOTICES,
        "",
        MSG_CHECK_NOTICES,
        StyleCheck::new(check_notices),
    ),
    style_check(
        subcommands::CHECK_OBJECT_PRIVACY,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_OBJECT_PRIVACY,
        StyleCheck::new(object_privacy::run),
    ),
    reader(
        subcommands::CHECK_REPEATED_CHAINS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_CHAINS,
        repeated_chains::run,
    ),
    reader(
        subcommands::CHECK_REPEATED_CLOSURES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_CLOSURES,
        repeated_closures::run,
    ),
    reader(
        subcommands::CHECK_REPEATED_MATCHES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_MATCHES,
        repeated_matches::run,
    ),
    style_check(
        subcommands::CHECK_RETIRED_NAMES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_RETIRED_NAMES,
        StyleCheck::new(retired_names::run),
    ),
    style_check(
        subcommands::CHECK_SETTING_KEYS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SETTING_KEYS,
        StyleCheck::new(setting_keys::run),
    ),
    hook(
        subcommands::CHECK_SHELL_COMMAND,
        MSG_CHECK_SHELL_COMMAND,
        shell_command::run,
    ),
    style_check(
        subcommands::CHECK_SOUND_OUTPUTS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SOUND_OUTPUTS,
        StyleCheck::new(sound_outputs::run),
    ),
    hook(
        subcommands::CHECK_STALE_BUILD,
        MSG_CHECK_STALE_BUILD,
        stale_build::run,
    ),
    tool(subcommands::CHECK_STYLE, "", MSG_CHECK_STYLE, check_style),
    tool(
        subcommands::CHECK_TEST_NAMES,
        "",
        MSG_CHECK_TEST_NAMES,
        check_test_names,
    ),
    style_check(
        subcommands::CHECK_TOUCHED_FUNCTIONS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_TOUCHED_FUNCTIONS,
        StyleCheck::new(touched_functions::run),
    ),
    style_check(
        subcommands::CHECK_TYPE_NAMES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_TYPE_NAMES,
        StyleCheck::new(type_names::run),
    ),
    style_check(
        subcommands::CHECK_UNUSED_ITEMS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_UNUSED_ITEMS,
        StyleCheck::new(unused_items::run),
    ),
    tool(
        subcommands::CLOSE_LANE,
        MSG_LANE_ARGUMENTS,
        MSG_CLOSE_LANE_HELP,
        close_lane,
    ),
    tool(
        subcommands::COMMIT_DESIGNS,
        MSG_COMMIT_DESIGNS_ARGUMENTS,
        MSG_COMMIT_DESIGNS,
        commit_designs,
    ),
    comparison(subcommands::COMPARE_LOAD, commands::LOAD),
    comparison(subcommands::COMPARE_LAYOUT, commands::LAYOUT),
    comparison(subcommands::COMPARE_MIGRATE, commands::MIGRATE),
    comparison(subcommands::COMPARE_SAVE, commands::SAVE),
    comparison(subcommands::COMPARE_EDITS, commands::EDITS),
    comparison(subcommands::COMPARE_PATTERN_EDITS, commands::PATTERN_EDITS),
    comparison(subcommands::COMPARE_RENDER, commands::RENDER),
    comparison(subcommands::COMPARE_TIMELINE, commands::TIMELINE),
    comparison(subcommands::COMPARE_PLAYER, generators::PLAYER),
    comparison(subcommands::COMPARE_MIDI, commands::MIDI),
    comparison(subcommands::COMPARE_IMPORT, commands::IMPORT),
    comparison(subcommands::COMPARE_WAV, commands::WAV),
    program(
        subcommands::COMPARE_ALL,
        MSG_COMPARE_ALL_ARGUMENTS,
        MSG_COMPARE_ALL,
        compare_all,
    ),
    tool(
        subcommands::COMPARE_WINDOW_RECORDS,
        "",
        MSG_COMPARE_WINDOW_RECORDS,
        compare_window_records,
    ),
    tool(
        subcommands::COMPARE_TEST_TIMES,
        MSG_COMPARE_TEST_TIMES_ARGUMENTS,
        MSG_COMPARE_TEST_TIMES,
        compare_test_times,
    ),
    reader(
        subcommands::COUNT_CODE_LINES,
        MSG_COUNT_CODE_LINES_ARGUMENTS,
        MSG_COUNT_CODE_LINES,
        code_lines::run,
    ),
    reader(
        subcommands::SORT_RUST_IMPORTS,
        MSG_SORT_RUST_IMPORTS_ARGUMENTS,
        MSG_SORT_RUST_IMPORTS,
        import_sorting::run,
    ),
    tool(
        subcommands::DRAW_MOCKUP_PICTURE,
        MSG_DRAW_MOCKUP_PICTURE_ARGUMENTS,
        MSG_DRAW_MOCKUP_PICTURE,
        draw_mockup_picture,
    ),
    tool(
        subcommands::EXPLAIN,
        MSG_EXPLAIN_ARGUMENTS,
        MSG_EXPLAIN,
        explain,
    ),
    program(
        subcommands::GENERATE_BOOT_ART,
        MSG_GENERATE_BOOT_ART_ARGUMENTS,
        MSG_GENERATE_BOOT_ART,
        generate_boot_art,
    ),
    tool(
        subcommands::GENERATE_NOTICES,
        "",
        MSG_GENERATE_NOTICES,
        generate_notices,
    ),
    tool(
        subcommands::OPEN_LANE,
        MSG_LANE_ARGUMENTS,
        MSG_OPEN_LANE_HELP,
        open_lane,
    ),
    tool(subcommands::PASSED, "", MSG_PASSED, passed),
    tool(
        subcommands::PULL_DESIGNS,
        "",
        MSG_PULL_DESIGNS,
        pull_designs,
    ),
    tool(
        subcommands::PUSH_DESIGNS,
        "",
        MSG_PUSH_DESIGNS,
        push_designs,
    ),
    tool(subcommands::RECORD_MAIN, "", MSG_RECORD_MAIN, record_main),
    tool(
        subcommands::RECORD_STEP_TIME,
        MSG_RECORD_STEP_TIME_ARGUMENTS,
        MSG_RECORD_STEP_TIME,
        record_step_time,
    ),
    tool(
        subcommands::RECORD_WINDOW,
        "",
        MSG_RECORD_WINDOW,
        record_window,
    ),
    tool(
        subcommands::RECORD_WINDOW_FOR,
        MSG_RECORD_WINDOW_FOR_ARGUMENTS,
        MSG_RECORD_WINDOW_FOR,
        record_window_for,
    ),
    program(subcommands::RUN, MSG_RUN_ARGUMENTS, MSG_RUN, run),
    program(
        subcommands::SHOW_HEADROOM,
        MSG_SHOW_HEADROOM_ARGUMENTS,
        MSG_SHOW_HEADROOM,
        show_headroom,
    ),
    program(
        subcommands::SHOW_PICTURES,
        MSG_SHOW_PICTURES_ARGUMENTS,
        MSG_SHOW_PICTURES,
        show_pictures,
    ),
    program(
        subcommands::SHOW_PICTURE_TIMES,
        MSG_SHOW_PICTURE_TIMES_ARGUMENTS,
        MSG_SHOW_PICTURE_TIMES,
        show_picture_times,
    ),
    program(
        subcommands::SHOW_STEP,
        MSG_SHOW_STEP_ARGUMENTS,
        MSG_SHOW_STEP,
        show_step,
    ),
    tool(
        subcommands::SHOW_TIMES,
        MSG_SHOW_TIMES_ARGUMENTS,
        MSG_SHOW_TIMES,
        show_times,
    ),
    tool(
        subcommands::TIME_TEST,
        MSG_TIME_TEST_ARGUMENTS,
        MSG_TIME_TEST,
        time_test,
    ),
];

/// A reader run on the arguments, each finding printed on a line, and the reader's own exit code.
fn print_reading(reader: Reader, arguments: &[String]) -> ExitCode {
    let mut report = Vec::new();
    let code = reader(arguments, &mut report);
    for line in &report {
        println!("{line}");
    }
    code
}

/// Every style check of the table over the whole program, side by side.
fn check_style(_: &[String]) -> ExitCode {
    let checks: Vec<(&'static str, StyleCheck)> = SUBCOMMANDS
        .iter()
        .filter_map(|subcommand| match subcommand.action() {
            HelperAction::StyleCheck(check) => Some((subcommand.name(), check)),
            HelperAction::Function(_) | HelperAction::Reader(_) | HelperAction::Comparison(_) => {
                None
            }
        })
        .collect();
    run_side_by_side(&checks)
}

fn show_headroom(arguments: &[String]) -> ExitCode {
    if let Some(unknown) = headroom::unknown_argument(arguments) {
        let words = [
            (fill::ARGUMENTS, MSG_SHOW_HEADROOM_ARGUMENTS.into()),
            (fill::TEXT, unknown.as_str().into()),
        ];
        eprintln!("{}", named(ERR_HEADROOM_WORD, &words));
        return ExitCode::from(MISUSED);
    }
    headroom::report(arguments);
    ExitCode::SUCCESS
}

/// Every comparison step, in the order compare-all runs them.
const EVERY_STEP: [&str; 12] = [
    commands::LOAD,
    commands::LAYOUT,
    commands::MIGRATE,
    commands::SAVE,
    commands::EDITS,
    commands::PATTERN_EDITS,
    commands::RENDER,
    commands::TIMELINE,
    generators::PLAYER,
    commands::MIDI,
    commands::IMPORT,
    commands::WAV,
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

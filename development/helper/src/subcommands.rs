// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's subcommands in one table: each its name, its arguments as its help shows them, what it does, and what
//! runs it with the arguments after its name. The usage and every subcommand's help are drawn from it.

use std::process::ExitCode;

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
use crate::mockup_picture::draw_mockup_picture;
use crate::notices::generate_notices;
use crate::pictures::{show_picture_times, show_pictures};
use crate::record_comparison::compare_window_records;
use crate::records::record_window;
use crate::song_measures::{
    generate_song_wav, record_songs, show_song_changes, show_song_levels, show_wizard_measure_list,
    show_wizard_song_measures, show_wizard_song_notes, show_wizard_subgenre_averages,
};
use crate::sound_levels::show_set_levels;
use crate::synth_presets::compare_synth_presets;
use crate::test_plan::{check_test_names, explain, passed, run};
use crate::test_times::{compare_test_times, show_times, time_test};
use crate::text::{
    ERR_HEADROOM_WORD, MSG_CHECK_BOOL_PARAMETERS, MSG_CHECK_CODE_FORMS, MSG_CHECK_CRATE_LINES,
    MSG_CHECK_CRATE_LINES_ARGUMENTS, MSG_CHECK_DEAD_CODE, MSG_CHECK_DEAD_CODE_ARGUMENTS,
    MSG_CHECK_DUPLICATE_FUNCTIONS, MSG_CHECK_ERROR_TYPES, MSG_CHECK_IMPORT_GROUPS,
    MSG_CHECK_LINT_LIMITS, MSG_CHECK_LINT_LIMITS_ARGUMENTS, MSG_CHECK_MAIN_PATHS,
    MSG_CHECK_NAMED_VALUES, MSG_CHECK_NAMED_VALUES_ARGUMENTS, MSG_CHECK_OBJECT_PRIVACY,
    MSG_CHECK_REPEATED_CHAINS, MSG_CHECK_REPEATED_CLOSURES, MSG_CHECK_REPEATED_MATCHES,
    MSG_CHECK_RETIRED_NAMES, MSG_CHECK_SETTING_KEYS, MSG_CHECK_SHELL_COMMAND,
    MSG_CHECK_SOUND_OUTPUTS, MSG_CHECK_STALE_BUILD, MSG_CHECK_TEST_NAMES,
    MSG_CHECK_TOUCHED_FUNCTIONS, MSG_CHECK_TYPE_NAMES, MSG_CHECK_UNUSED_ITEMS, MSG_CLOSE_LANE_HELP,
    MSG_COMPARE_ALL, MSG_COMPARE_ALL_ARGUMENTS, MSG_COMPARE_ARGUMENTS, MSG_COMPARE_STEP,
    MSG_COMPARE_SYNTH_PRESETS, MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS, MSG_COMPARE_TEST_TIMES,
    MSG_COMPARE_TEST_TIMES_ARGUMENTS, MSG_COMPARE_WINDOW_RECORDS,
    MSG_COMPARE_WINDOW_RECORDS_ARGUMENTS, MSG_COUNT_CODE_LINES, MSG_COUNT_CODE_LINES_ARGUMENTS,
    MSG_DRAW_MOCKUP_PICTURE, MSG_DRAW_MOCKUP_PICTURE_ARGUMENTS, MSG_EXPLAIN, MSG_EXPLAIN_ARGUMENTS,
    MSG_FILES_ARGUMENTS, MSG_GENERATE_BOOT_ART, MSG_GENERATE_BOOT_ART_ARGUMENTS,
    MSG_GENERATE_NOTICES, MSG_GENERATE_NOTICES_ARGUMENTS, MSG_GENERATE_SONG_WAV,
    MSG_GENERATE_SONG_WAV_ARGUMENTS, MSG_LANE_ARGUMENTS, MSG_NO_ARGUMENTS, MSG_OPEN_LANE_HELP,
    MSG_PASSED, MSG_RECORD_SONGS, MSG_RECORD_WINDOW, MSG_RECORD_WINDOW_ARGUMENTS, MSG_RUN,
    MSG_RUN_ARGUMENTS, MSG_SHOW_HEADROOM, MSG_SHOW_HEADROOM_ARGUMENTS, MSG_SHOW_PICTURES,
    MSG_SHOW_PICTURES_ARGUMENTS, MSG_SHOW_PICTURE_TIMES, MSG_SHOW_PICTURE_TIMES_ARGUMENTS,
    MSG_SHOW_SET_LEVELS, MSG_SHOW_SET_LEVELS_ARGUMENTS, MSG_SHOW_SONG_CHANGES,
    MSG_SHOW_SONG_LEVELS, MSG_SHOW_SONG_LEVELS_ARGUMENTS, MSG_SHOW_STEP, MSG_SHOW_STEP_ARGUMENTS,
    MSG_SHOW_TIMES, MSG_SHOW_TIMES_ARGUMENTS, MSG_SHOW_WIZARD_MEASURE_LIST,
    MSG_SHOW_WIZARD_SONG_MEASURES, MSG_SHOW_WIZARD_SONG_NOTES,
    MSG_SHOW_WIZARD_SONG_NOTES_ARGUMENTS, MSG_SHOW_WIZARD_SUBGENRE_AVERAGES,
    MSG_SHOW_WIZARD_SUBGENRE_AVERAGES_ARGUMENTS, MSG_SORT_RUST_IMPORTS,
    MSG_SORT_RUST_IMPORTS_ARGUMENTS, MSG_STYLES_ARGUMENTS, MSG_STYLE_ARGUMENT, MSG_TIME_TEST,
    MSG_TIME_TEST_ARGUMENTS,
};
use crate::work_lanes::{close_lane, open_lane};
use crate::{headroom, shell_command, show_step, stale_build, MISUSED};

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
        Subcommand::tool(name, "", description, run)
    }

    /// A subcommand of the helper's own that runs on any build: it uses none of the program, or builds it itself.
    const fn tool(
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

    /// Whether the subcommand runs the program: each that needs the helper's build current, and the record of the
    /// window, which builds the tests it runs itself.
    pub(crate) fn runs_program(&self) -> bool {
        self.build == Build::Current || self.name == subcommands::RECORD_WINDOW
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
        subcommands::CHECK_BOOL_PARAMETERS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_BOOL_PARAMETERS,
        bool_parameters::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_CODE_FORMS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_CODE_FORMS,
        code_forms::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_CRATE_LINES,
        MSG_CHECK_CRATE_LINES_ARGUMENTS,
        MSG_CHECK_CRATE_LINES,
        crate_lines::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_DEAD_CODE,
        MSG_CHECK_DEAD_CODE_ARGUMENTS,
        MSG_CHECK_DEAD_CODE,
        dead_code::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_DUPLICATE_FUNCTIONS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_DUPLICATE_FUNCTIONS,
        duplicate_functions::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_ERROR_TYPES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_ERROR_TYPES,
        error_types::run,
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
        subcommands::CHECK_REPEATED_CHAINS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_CHAINS,
        repeated_chains::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_REPEATED_CLOSURES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_CLOSURES,
        repeated_closures::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_REPEATED_MATCHES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_REPEATED_MATCHES,
        repeated_matches::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_RETIRED_NAMES,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_RETIRED_NAMES,
        retired_names::run,
    ),
    Subcommand::reader(
        subcommands::CHECK_SETTING_KEYS,
        MSG_FILES_ARGUMENTS,
        MSG_CHECK_SETTING_KEYS,
        setting_keys::run,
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
    Subcommand::tool(
        subcommands::CHECK_TEST_NAMES,
        "",
        MSG_CHECK_TEST_NAMES,
        check_test_names,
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
    Subcommand::tool(
        subcommands::CLOSE_LANE,
        MSG_LANE_ARGUMENTS,
        MSG_CLOSE_LANE_HELP,
        close_lane,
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
    Subcommand::comparison(subcommands::COMPARE_MIDI, commands::MIDI),
    Subcommand::comparison(subcommands::COMPARE_LIVE, commands::LIVE),
    Subcommand::comparison(subcommands::COMPARE_IMPORT, commands::IMPORT),
    Subcommand::comparison(subcommands::COMPARE_WAV, commands::WAV),
    Subcommand::program(
        subcommands::COMPARE_ALL,
        MSG_COMPARE_ALL_ARGUMENTS,
        MSG_COMPARE_ALL,
        compare_all,
    ),
    Subcommand::tool(
        subcommands::COMPARE_WINDOW_RECORDS,
        MSG_COMPARE_WINDOW_RECORDS_ARGUMENTS,
        MSG_COMPARE_WINDOW_RECORDS,
        compare_window_records,
    ),
    Subcommand::program(
        subcommands::COMPARE_SYNTH_PRESETS,
        MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS,
        MSG_COMPARE_SYNTH_PRESETS,
        compare_synth_presets,
    ),
    Subcommand::tool(
        subcommands::COMPARE_TEST_TIMES,
        MSG_COMPARE_TEST_TIMES_ARGUMENTS,
        MSG_COMPARE_TEST_TIMES,
        compare_test_times,
    ),
    Subcommand::reader(
        subcommands::COUNT_CODE_LINES,
        MSG_COUNT_CODE_LINES_ARGUMENTS,
        MSG_COUNT_CODE_LINES,
        code_lines::run,
    ),
    Subcommand::reader(
        subcommands::SORT_RUST_IMPORTS,
        MSG_SORT_RUST_IMPORTS_ARGUMENTS,
        MSG_SORT_RUST_IMPORTS,
        import_sorting::run,
    ),
    Subcommand::tool(
        subcommands::DRAW_MOCKUP_PICTURE,
        MSG_DRAW_MOCKUP_PICTURE_ARGUMENTS,
        MSG_DRAW_MOCKUP_PICTURE,
        draw_mockup_picture,
    ),
    Subcommand::tool(
        subcommands::EXPLAIN,
        MSG_EXPLAIN_ARGUMENTS,
        MSG_EXPLAIN,
        explain,
    ),
    Subcommand::program(
        subcommands::GENERATE_BOOT_ART,
        MSG_GENERATE_BOOT_ART_ARGUMENTS,
        MSG_GENERATE_BOOT_ART,
        generate_boot_art,
    ),
    Subcommand::tool(
        subcommands::GENERATE_NOTICES,
        MSG_GENERATE_NOTICES_ARGUMENTS,
        MSG_GENERATE_NOTICES,
        generate_notices,
    ),
    Subcommand::program(
        subcommands::RECORD_SONGS,
        MSG_STYLE_ARGUMENT,
        MSG_RECORD_SONGS,
        record_songs,
    ),
    Subcommand::tool(
        subcommands::OPEN_LANE,
        MSG_LANE_ARGUMENTS,
        MSG_OPEN_LANE_HELP,
        open_lane,
    ),
    Subcommand::tool(subcommands::PASSED, "", MSG_PASSED, passed),
    Subcommand::tool(
        subcommands::RECORD_WINDOW,
        MSG_RECORD_WINDOW_ARGUMENTS,
        MSG_RECORD_WINDOW,
        record_window,
    ),
    Subcommand::program(subcommands::RUN, MSG_RUN_ARGUMENTS, MSG_RUN, run),
    Subcommand::program(
        subcommands::SHOW_HEADROOM,
        MSG_SHOW_HEADROOM_ARGUMENTS,
        MSG_SHOW_HEADROOM,
        show_headroom,
    ),
    Subcommand::program(
        subcommands::SHOW_WIZARD_MEASURE_LIST,
        "",
        MSG_SHOW_WIZARD_MEASURE_LIST,
        show_wizard_measure_list,
    ),
    Subcommand::program(
        subcommands::SHOW_PICTURES,
        MSG_SHOW_PICTURES_ARGUMENTS,
        MSG_SHOW_PICTURES,
        show_pictures,
    ),
    Subcommand::program(
        subcommands::SHOW_PICTURE_TIMES,
        MSG_SHOW_PICTURE_TIMES_ARGUMENTS,
        MSG_SHOW_PICTURE_TIMES,
        show_picture_times,
    ),
    Subcommand::program(
        subcommands::GENERATE_SONG_WAV,
        MSG_GENERATE_SONG_WAV_ARGUMENTS,
        MSG_GENERATE_SONG_WAV,
        generate_song_wav,
    ),
    Subcommand::program(
        subcommands::SHOW_SONG_LEVELS,
        MSG_SHOW_SONG_LEVELS_ARGUMENTS,
        MSG_SHOW_SONG_LEVELS,
        show_song_levels,
    ),
    Subcommand::program(
        subcommands::SHOW_SET_LEVELS,
        MSG_SHOW_SET_LEVELS_ARGUMENTS,
        MSG_SHOW_SET_LEVELS,
        show_set_levels,
    ),
    Subcommand::program(
        subcommands::SHOW_SONG_CHANGES,
        MSG_STYLE_ARGUMENT,
        MSG_SHOW_SONG_CHANGES,
        show_song_changes,
    ),
    Subcommand::program(
        subcommands::SHOW_WIZARD_SONG_MEASURES,
        MSG_STYLES_ARGUMENTS,
        MSG_SHOW_WIZARD_SONG_MEASURES,
        show_wizard_song_measures,
    ),
    Subcommand::program(
        subcommands::SHOW_WIZARD_SONG_NOTES,
        MSG_SHOW_WIZARD_SONG_NOTES_ARGUMENTS,
        MSG_SHOW_WIZARD_SONG_NOTES,
        show_wizard_song_notes,
    ),
    Subcommand::program(
        subcommands::SHOW_WIZARD_SUBGENRE_AVERAGES,
        MSG_SHOW_WIZARD_SUBGENRE_AVERAGES_ARGUMENTS,
        MSG_SHOW_WIZARD_SUBGENRE_AVERAGES,
        show_wizard_subgenre_averages,
    ),
    Subcommand::program(
        subcommands::SHOW_STEP,
        MSG_SHOW_STEP_ARGUMENTS,
        MSG_SHOW_STEP,
        show_step,
    ),
    Subcommand::tool(
        subcommands::SHOW_TIMES,
        MSG_SHOW_TIMES_ARGUMENTS,
        MSG_SHOW_TIMES,
        show_times,
    ),
    Subcommand::tool(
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
    commands::MIDI,
    commands::LIVE,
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

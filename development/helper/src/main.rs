// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-helper: llamatron's development tool, a subcommand for each check, comparison, generated file,
//! measurement and chore of the work, listed when it is run with no arguments; each answers --help.

mod circuit_board;
mod comparing;
mod constants;
mod digests;
mod edits;
mod fresh;
mod headroom;
mod import;
mod mockup_picture;
mod notices;
mod pictures;
mod players;
mod program_output;
mod record_comparison;
mod records;
mod renders;
mod shell_command;
mod song_measures;
mod sound_levels;
mod stale_build;
mod steps;
mod subcommands;
mod synth_presets;
mod test_plan;
mod test_times;
mod text;
mod work_lanes;
mod workspace;

use std::process::ExitCode;

use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use self::steps::run_step;
use self::subcommands::{Build, Subcommand, SUBCOMMANDS};
use self::text::{
    MSG_FOLDER_NOT_ENTERED, MSG_NO_FOLDER_NAMED, MSG_NO_SUCH_SUBCOMMAND, MSG_SUBCOMMAND_HELP,
    MSG_SUBCOMMAND_LINE, MSG_USAGE,
};
use crate::constants::shell_command::FOLDER_OPTION;
use crate::constants::subcommands::SHOW_STEP;

/// The made-up routes give every fourth track a built-in sound; an edited step's velocity; the steps the pattern
/// edits add.
const SYNTH_EVERY: usize = 4;
const EDITED_VELOCITY: i128 = 100;
const ADDED_STEPS: i128 = 2;
/// The made-up routes' other turns: three ports, sixteen channels, a program on every other track and a device's
/// latency, in seconds, on every fifth.
const MADE_UP_PORTS: usize = 3;
const CHANNELS: usize = 16;
const PROGRAM_EVERY: usize = 2;
const LATENCY_EVERY: usize = 5;
const MADE_UP_LATENCY: f64 = 0.01;
/// What the tool exits with when it is called wrongly.
const MISUSED: u8 = 2;
/// What a step exits with for a set it does not apply to, such as the WAV step for a song that plays on FluidSynth.
const DOES_NOT_APPLY: u8 = 4;
/// The import's choices tried besides its first: the shortest and the longest a longest pattern may be, and step sizes
/// of a sixteenth and a quarter.
const SHORTEST_LONGEST_PATTERN: i64 = 8;
const LONGEST_LONGEST_PATTERN: i64 = 128;
const SIXTEENTH: i128 = 16;
const QUARTER: i128 = 4;
/// The degree the edits set.
const EDITED_DEGREE: i128 = 3;

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let arguments = match enter_named_folders(&given) {
        Ok(arguments) => arguments,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(MISUSED);
        }
    };
    let Some(name) = arguments.first().filter(|name| *name != HELP_OPTION) else {
        print_usage();
        return ExitCode::SUCCESS;
    };
    let Some(subcommand) = Subcommand::named(name) else {
        eprintln!(
            "{}",
            named(
                MSG_NO_SUCH_SUBCOMMAND,
                &[(fill::NAME, name.as_str().into())]
            )
        );
        print_usage();
        return ExitCode::from(MISUSED);
    };
    let given = &arguments[1..];
    if given.iter().any(|argument| argument == HELP_OPTION) {
        println!("{}", filled(MSG_SUBCOMMAND_HELP, subcommand));
        return ExitCode::SUCCESS;
    }
    if subcommand.build() == Build::Current {
        if let Some(file) = fresh::newer_code() {
            let shown = file.display().to_string();
            eprintln!(
                "{}",
                named(
                    errors::ERR_TOOL_BUILT_BEFORE_CHANGE,
                    &[(fill::FILE, shown.as_str().into())]
                )
            );
            return ExitCode::from(1);
        }
    }
    subcommand.run(given)
}

/// The option every subcommand answers with its usage.
const HELP_OPTION: &str = "--help";

/// The arguments after each folder `-C` names, the helper's folder changed to each in turn, the next from the one
/// before, as git's `-C` does, so that every subcommand works there as if started there; the shell's folder where none
/// is named.
fn enter_named_folders(arguments: &[String]) -> Result<&[String], String> {
    match arguments {
        [option, folder, rest @ ..] if option == FOLDER_OPTION => {
            std::env::set_current_dir(folder).map_err(|error| {
                let words = [
                    (fill::FILE, folder.as_str().into()),
                    (fill::TEXT, error.to_string().into()),
                ];
                named(MSG_FOLDER_NOT_ENTERED, &words)
            })?;
            enter_named_folders(rest)
        }
        [option] if option == FOLDER_OPTION => Err(named(
            MSG_NO_FOLDER_NAMED,
            &[(fill::NAME, FOLDER_OPTION.into())],
        )),
        _ => Ok(arguments),
    }
}

/// The usage, and every subcommand with its arguments and what it does.
fn print_usage() {
    println!("{MSG_USAGE}\n");
    for subcommand in SUBCOMMANDS {
        println!("{}", filled(MSG_SUBCOMMAND_LINE, subcommand));
    }
}

/// A template filled with a subcommand's name, arguments and description.
fn filled(template: &str, subcommand: &Subcommand) -> String {
    named(
        template,
        &[
            (fill::NAME, subcommand.name().into()),
            (fill::ARGUMENTS, subcommand.arguments().into()),
            (fill::DESCRIPTION, subcommand.description().into()),
        ],
    )
}

/// What one comparison step makes of a set, printed as the comparisons read it, and the step's own exit code.
fn show_step(arguments: &[String]) -> ExitCode {
    let (Some(step), Some(path)) = (arguments.first(), arguments.get(1)) else {
        if let Some(subcommand) = Subcommand::named(SHOW_STEP) {
            eprintln!("{}", filled(MSG_SUBCOMMAND_HELP, subcommand));
        }
        return ExitCode::from(MISUSED);
    };
    let (mut out, mut err) = (String::new(), String::new());
    let code = run_step(step, path, &mut out, &mut err);
    print!("{out}");
    eprint!("{err}");
    ExitCode::from(code)
}

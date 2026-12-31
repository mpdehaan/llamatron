// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-helper: llamatron's development tool, a subcommand for each check, comparison, generated file,
//! measurement and chore of the work, listed when it is run with no arguments; each answers --help.

mod check_runs;
mod circuit_board;
mod comparing;
mod constants;
mod designs_folder;
mod digests;
mod edits;
mod folder_sizes;
mod fresh;
mod headroom;
mod import;
mod made_paths;
mod mockup_picture;
mod notices;
mod pictures;
mod players;
mod program_output;
mod record_comparison;
// The file of the window's tests itself, in place of their crate: with the crate, every change of the window would run
// the comparisons of the exports again, which this program makes and which never open the window.
#[expect(
    unreachable_pub,
    reason = "the window's crate offers these names to its program's tests"
)]
#[path = "../../../src/ux/src/testing/constants/record_names.rs"]
mod record_names;
mod recorded_passes;
mod records;
mod renders;
mod replaced_builds;
mod run_lock;
mod shared_records;
mod shell_command;
mod stale_build;
mod steps;
mod style_checks;
mod subcommands;
mod test_plan;
mod test_results;
mod test_times;
mod text;
mod work_lanes;
mod workspace;

use std::process::ExitCode;

use llamatron_checks::command_line::MISUSED;

use self::steps::run_step;
use self::subcommands::TOOL;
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
    TOOL.run()
}

/// What one comparison step makes of a set, printed as the comparisons read it, and the step's own exit code.
fn show_step(arguments: &[String]) -> ExitCode {
    let (Some(step), Some(path)) = (arguments.first(), arguments.get(1)) else {
        if let Some(subcommand) = TOOL.subcommand(SHOW_STEP) {
            eprintln!("{}", TOOL.help(subcommand));
        }
        return ExitCode::from(MISUSED);
    };
    let (mut out, mut err) = (String::new(), String::new());
    let code = run_step(step, path, &mut out, &mut err);
    print!("{out}");
    eprint!("{err}");
    ExitCode::from(code)
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-helper: llamatron's development tool, a subcommand for each check, comparison, generated file,
//! measurement and chore of the work, listed when it is run with no arguments; each answers --help.

mod constants;
mod edits;
mod explore;
mod fresh;
mod headroom;
mod import;
mod key_walk;
mod layout_checks;
mod players;
mod renders;
mod screen_names;
mod shots;
mod steps;
mod subcommands;
mod text;
mod tour;
mod workspace;

use std::process::ExitCode;

use llamatron_strings::text::fill;
use llamatron_strings::{characters, errors, named};

use self::steps::run_step;
use self::subcommands::{Build, Subcommand, SUBCOMMANDS};
use self::text::{MSG_NO_SUCH_SUBCOMMAND, MSG_SUBCOMMAND_HELP, MSG_SUBCOMMAND_LINE, MSG_USAGE};
use crate::constants::subcommands::SHOW_STEP;

/// The separator between the parts of a tour key, which no key or name holds.
const UNIT_SEPARATOR: char = '\x1f';
/// The blank a screenshot draws for a space, which the screens compare as a space.
const NO_BREAK_SPACE: char = '\u{a0}';

/// The made-up routes give every fourth track a built-in sound; an edited step's velocity; the steps the pattern
/// edits add; and how many times the tour presses a key in a row.
const SYNTH_EVERY: usize = 4;
const EDITED_VELOCITY: i128 = 100;
const ADDED_STEPS: i128 = 2;
const FOUR_TIMES: usize = 4;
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
/// Where each argument stands after the command: a step's set first, then an output file or a play's seconds, then the
/// screens' keys, width and height.
const OUT_PLACE: usize = 2;
const SECONDS_PLACE: usize = 2;
const KEYS_PLACE: usize = 2;
const WIDTH_PLACE: usize = 3;
const HEIGHT_PLACE: usize = 4;
/// How long a play lasts where none is given, in seconds, and how often it ticks, in milliseconds.
const PLAYED_SECONDS: f64 = 3.0;
const TICK_MILLISECONDS: u64 = 30;
/// The import's choices tried besides its first: the shortest and the longest a longest pattern may be, and step sizes
/// of a sixteenth and a quarter.
const SHORTEST_LONGEST_PATTERN: i64 = 8;
const LONGEST_LONGEST_PATTERN: i64 = 128;
const SIXTEENTH: i128 = 16;
const QUARTER: i128 = 4;
/// The degree the edits set.
const EDITED_DEGREE: i128 = 3;
const FIVE_TIMES: usize = 5;
const SIX_TIMES: usize = 6;

/// Answer step after step on one process, so that no set starts a program of its own: each line read is a step and a
/// set's path, separated by a tab, and each answer is its code, the lengths in bytes of what it printed and of what went
/// wrong, separated by tabs, on a line, then the two texts.
fn serve(_arguments: &[String]) -> ExitCode {
    use std::io::{BufRead, Write as _};
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Some((command, path)) = line.split_once(characters::TAB) else {
            continue;
        };
        let (mut out, mut err) = (String::new(), String::new());
        let code = run_step(command, path, &mut out, &mut err);
        let _ = write!(stdout, "{code}\t{}\t{}\n{out}{err}", out.len(), err.len());
        let _ = stdout.flush();
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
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

/// The seed every comparison renders from, the harness's RENDER_SEED.
const RENDER_SEED: i64 = 1;

#[cfg(test)]
mod tests {
    use crate::shots::with_folder_shown_as_home;

    /// A screen of one line, its pieces' styles left plain.
    fn line_of(pieces: &[&str]) -> Vec<Vec<(String, String)>> {
        vec![pieces
            .iter()
            .map(|piece| (piece.to_string(), String::new()))
            .collect()]
    }

    /// The text of a screen's one line.
    fn text_of(screen: &[Vec<(String, String)>]) -> String {
        screen[0].iter().map(|(text, _)| text.as_str()).collect()
    }

    #[test]
    fn a_shot_shows_the_home_folder_as_a_tilde_and_keeps_its_width() {
        let home = "/Users/someone";
        let path = format!("Path {home}/songs/first.yml");
        let room = "   ";
        let before = line_of(&[&path, room]);
        let width = text_of(&before).chars().count();
        let after = text_of(&with_folder_shown_as_home(before, home));
        assert!(!after.contains(home));
        assert!(after.starts_with("Path ~/songs/first.yml"));
        assert_eq!(after.chars().count(), width);
    }
}

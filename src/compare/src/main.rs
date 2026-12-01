// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-compare: what llamatron makes of a set, printed for internal_tools/compare_llamatron.py to hold against
//! the retired Python program's answers, and the walks, screenshots and key map built on llamatron's own pages.
//!
//! `llamatron-compare load SET` prints the set file's data as JSON, as Python's json.dumps writes what PyYAML loaded;
//! `llamatron-compare layout SET` writes that data back as a set file, as the Python writer lays it out;
//! `llamatron-compare migrate SET` moves the data to today's layout, into the objects' layout and back, and writes it;
//! `llamatron-compare save SET` reads the set into objects and saves it, as the Python program saves a set.

mod edits;
mod explore;
mod fresh;
mod headroom;
mod import;
mod json;
mod key_walk;
mod layout_checks;
mod players;
mod renders;
mod shots;
mod steps;
mod tour;

use std::fmt::Write;
use std::process::ExitCode;

use llamatron_model::file::data::loading::load;
use llamatron_model::file::data::written::json_text;
use llamatron_model::file::data::Data;
use llamatron_names::units::HALVES;
use llamatron_names::{characters, command_names, export_kinds, file_format, fill, keys, spec};
use llamatron_strings::{errors, named};

use self::edits::{
    edits_of, pattern_edits_of, rational_text, HOME_SHOWN, HOME_VARIABLE, SHOT_COLUMNS, SHOT_ROWS,
    VERSION_PLACEHOLDER,
};
use self::explore::{explore, keymap};
use self::import::imported;
use self::json::{json, json_written};
use self::players::{is_tempo_message, made_up_routes, players};
use self::renders::{exported_live, exported_midi, rendered_songs, timelines, NEW_SET};
use self::shots::{screenshots, shot_changes};
use self::steps::{play_set, run_step, screens_of_set, wav_of_set};
use self::tour::{
    toured, DIVIDED_STEP_PARTS, EDITED_SECTIONS, EVERY_OTHER, INVERTED_OCTAVE, INVERTED_SCALE,
    RENAMED, TONES_OCTAVE,
};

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
fn serve() -> ExitCode {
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
    if let Some(file) = fresh::newer_code() {
        let shown = file.display().to_string();
        let said = named(
            errors::ERR_TOOL_BUILT_BEFORE_CHANGE,
            &[(fill::FILE, shown.as_str().into())],
        );
        eprintln!("{said}");
        return ExitCode::from(1);
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some(command_names::KEYMAP) {
        return keymap(
            arguments.get(1).map(String::as_str),
            arguments.get(OUT_PLACE).map(String::as_str),
        );
    }
    if arguments.first().map(String::as_str) == Some(command_names::EXPLORE) {
        return explore(arguments.get(1).map(String::as_str));
    }
    if arguments.first().map(String::as_str) == Some(command_names::SHOT_CHANGES) {
        return shot_changes(
            arguments.get(1).map(String::as_str),
            arguments.get(OUT_PLACE).map(String::as_str),
        );
    }
    if arguments.first().map(String::as_str) == Some(command_names::HEADROOM) {
        headroom::report(&arguments[1..]);
        return ExitCode::SUCCESS;
    }
    if arguments.first().map(String::as_str) == Some(command_names::SCREENSHOTS) {
        return screenshots(arguments.get(1).map(String::as_str));
    }
    if arguments.first().map(String::as_str) == Some(command_names::SERVE) {
        return serve();
    }
    let (Some(command), Some(path)) = (arguments.first(), arguments.get(1)) else {
        eprintln!("usage: llamatron-compare load SET");
        return ExitCode::from(MISUSED);
    };
    if command == command_names::SERVE {
        return serve();
    }
    if !matches!(
        command.as_str(),
        command_names::PLAY | export_kinds::WAV | command_names::SCREENS
    ) {
        let (mut out, mut err) = (String::new(), String::new());
        let code = run_step(command, path, &mut out, &mut err);
        print!("{out}");
        eprint!("{err}");
        return ExitCode::from(code);
    }
    match command.as_str() {
        command_names::PLAY => play_set(path, &arguments),
        export_kinds::WAV => wav_of_set(path, &arguments),
        command_names::SCREENS => screens_of_set(path, &arguments),
        other => {
            eprintln!("llamatron-compare: a command it does not know: {other}");
            ExitCode::from(MISUSED)
        }
    }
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

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-chains: the Markov chains of one or more scores, Humdrum **kern or MIDI, printed as JSON. Each note of a
//! melody is a figure: its chord's Roman numeral, its degree, its length and the step of the bar it starts on. For each
//! of seven families, which keep some of those aspects and leave the rest out, and each width from three to ten, every
//! window of figures in a row is written with how many times each next figure follows it; several scores' counts are
//! added together, no window running from one score into the next.
//!
//! `llamatron-chains SCORE...` prints the chains of the scores; `llamatron-chains --figures SCORE...` prints their
//! figures instead, a bar a line, for checking a reading against the score. `llamatron-chains --motion FOLDER` prints
//! how the melodies of the corpus under the folder move, by collection, period and in all, in place of chains.

mod chains;
mod dump;
mod figures;
mod kern;
mod midi;
mod motion;
mod names;
mod texts;

use std::path::Path;
use std::process::ExitCode;

use llamatron_names::characters::NEWLINE;
use llamatron_strings::named;

use self::chains::{add_chains, chains_of};
use self::dump::{dump_chains, figures_by_bar, Dumped, Work};
use self::figures::figures_of;
use self::kern::{read_score, Score};
use self::midi::read_midi_score;
use self::motion::measure_corpus;

/// What the tool exits with when it is called wrongly or cannot read its score.
const MISUSED: u8 = 2;

/// The score in a file: a MIDI file by its ending, a **kern score otherwise; None where it cannot be read.
fn score_at(path: &Path) -> Option<Score> {
    let is_midi = path
        .extension()
        .and_then(|ending| ending.to_str())
        .is_some_and(|ending| names::MIDI_ENDINGS.contains(&ending));
    if is_midi {
        return read_midi_score(&std::fs::read(path).ok()?).ok();
    }
    Some(read_score(&std::fs::read_to_string(path).ok()?))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, folder] = arguments.as_slice() {
        if flag == names::MOTION_FLAG {
            return print_motion(Path::new(folder));
        }
    }
    let only_figures = arguments
        .iter()
        .any(|argument| argument == names::FIGURES_FLAG);
    let paths: Vec<&String> = arguments
        .iter()
        .filter(|argument| *argument != names::FIGURES_FLAG)
        .collect();
    let mut works = Vec::new();
    for path in &paths {
        let Some(score) = score_at(Path::new(path)) else {
            eprintln!("{}", texts::MSG_USAGE);
            return ExitCode::from(MISUSED);
        };
        let name = Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_string();
        works.push(Work {
            name,
            figures: figures_of(&score),
        });
    }
    if works.is_empty() {
        eprintln!("{}", texts::MSG_USAGE);
        return ExitCode::from(MISUSED);
    }
    if only_figures {
        print_figures(&works);
        return ExitCode::SUCCESS;
    }
    let mut families = chains_of(&works[0].figures.figures);
    for work in &works[1..] {
        add_chains(&mut families, chains_of(&work.figures.figures));
    }
    print!(
        "{}",
        dump_chains(&Dumped {
            works: &works,
            families: &families,
        })
    );
    ExitCode::SUCCESS
}

/// The melodic motion of the corpus under a folder, printed.
fn print_motion(folder: &Path) -> ExitCode {
    match measure_corpus(folder) {
        Ok(lines) => {
            println!("{}", lines.join(&NEWLINE.to_string()));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(MISUSED)
        }
    }
}

/// Each work's figures, a bar a line, for checking a reading against the score.
fn print_figures(works: &[Work]) {
    for work in works {
        for (bar, line) in figures_by_bar(&work.figures.figures) {
            let filled = named(
                texts::MSG_FIGURES_BAR,
                &[
                    (names::BAR_FILL, bar.to_string().as_str().into()),
                    (names::FIGURES_FILL, line.as_str().into()),
                ],
            );
            println!("{filled}");
        }
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-chains: the Markov chains of a score in the Humdrum **kern format, printed as YAML. Each note of the
//! melody is a figure: its chord's Roman numeral, its degree, its length and the step of the bar it starts on. For each
//! of seven families, which keep some of those aspects and leave the rest out, and each width from three to ten, every
//! window of figures in a row is written with how many times each next figure follows it.
//!
//! `llamatron-chains SCORE.krn` prints the chains of the score; `llamatron-chains --figures SCORE.krn` prints its figures
//! instead, a bar a line, for checking the reading against the score.

mod chains;
mod dump;
mod figures;
mod kern;
mod midi;
mod names;
mod texts;

use std::path::Path;
use std::process::ExitCode;

use llamatron_strings::named;

use self::chains::chains_of;
use self::dump::{dump_chains, figures_by_bar, Dumped};
use self::figures::figures_of;
use self::kern::{read_score, Score};
use self::midi::read_midi_score;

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
    let only_figures = arguments
        .iter()
        .any(|argument| argument == names::FIGURES_FLAG);
    let Some(path) = arguments
        .iter()
        .find(|argument| *argument != names::FIGURES_FLAG)
    else {
        eprintln!("{}", texts::MSG_USAGE);
        return ExitCode::from(MISUSED);
    };
    let Some(score) = score_at(Path::new(path)) else {
        eprintln!("{}", texts::MSG_USAGE);
        return ExitCode::from(MISUSED);
    };
    let figures = figures_of(&score);
    if only_figures {
        for (bar, line) in figures_by_bar(&figures.figures) {
            let filled = named(
                texts::MSG_FIGURES_BAR,
                &[
                    (names::BAR_FILL, bar.to_string().as_str().into()),
                    (names::FIGURES_FILL, line.as_str().into()),
                ],
            );
            println!("{filled}");
        }
        return ExitCode::SUCCESS;
    }
    let families = chains_of(&figures.figures);
    let work = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    print!(
        "{}",
        dump_chains(&Dumped {
            work,
            figures: &figures,
            families: &families,
        })
    );
    ExitCode::SUCCESS
}

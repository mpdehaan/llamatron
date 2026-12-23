// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud a set's song is as the ear weighs it, played offline: the whole of it and each of its tracks alone, section
//! by section, and how far each drum's hits stand over the rest of the band.

pub(crate) mod drums;
pub(crate) mod levels;
mod set_report;
mod stems;
#[cfg(test)]
mod tests;
mod text;

use std::path::Path;
use std::process::ExitCode;

use llamatron_document::Document;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::levels::SongLevels;
use self::set_report::drum_rows;
use self::text::{MSG_DRUM_COLUMNS, MSG_NAME_A_SET, MSG_SET_NOT_PLAYED};

/// Prints every drum of the current song of each set named, scene by scene, with how far its hits stand over the rest
/// of the band.
pub(crate) fn show_drum_levels(files: &[String]) -> ExitCode {
    if files.is_empty() {
        eprintln!("{MSG_NAME_A_SET}");
        return ExitCode::FAILURE;
    }
    println!("{MSG_DRUM_COLUMNS}");
    for file in files {
        match rows_of(file) {
            Ok(rows) => rows.iter().for_each(|row| println!("{row}")),
            Err(problem) => {
                let refused = [
                    (fill::FILE, file.as_str().into()),
                    (fill::PROBLEM, problem.as_str().into()),
                ];
                eprintln!("{}", named(MSG_SET_NOT_PLAYED, &refused));
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn rows_of(file: &str) -> Result<Vec<String>, String> {
    let document = Document::open(Path::new(file)).map_err(|error| error.to_string())?;
    let levels = SongLevels::of_song(&document, COMPARISON_SEED)?;
    Ok(drum_rows(file, &document, &levels))
}

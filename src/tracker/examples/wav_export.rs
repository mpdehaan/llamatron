// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Export a song of a set as a WAV file, as Ctrl+X's WAV does: `cargo run --release --example wav_export SET OUT.wav [SONG]`,
//! the set's first song where none is named.

use std::process::ExitCode;

/// Where the set, the WAV file and the song stand among the arguments, after the program's own name.
const SET_PLACE: usize = 1;
use llamatron_names::environment;
use llamatron_strings::cli;
use llamatron_strings::named;
const OUT_PLACE: usize = 2;
const SONG_PLACE: usize = 3;

/// Write the WAV file of a song of the set, saying why where it cannot.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().collect();
    let (Some(set), Some(out)) = (arguments.get(SET_PLACE), arguments.get(OUT_PLACE)) else {
        eprintln!("{}", named(cli::MSG_WAV_EXPORT_USAGE, &[]));
        return ExitCode::FAILURE;
    };
    let song = arguments.get(SONG_PLACE).cloned();
    let exported = llamatron_tracker::document::Document::open(std::path::Path::new(set))
        .map(|mut document| {
            if let Some(song) = &song {
                document.select_song(song);
            }
            document
        })
        .and_then(|document| {
            // A seed in LLAMATRON_SEED renders the song's random parts from it, so that two programs' WAV files can compare.
            let seed = std::env::var(environment::LLAMATRON_SEED)
                .ok()
                .and_then(|seed| seed.parse::<i64>().ok());
            let grid = match seed {
                None => document.rendered()?,
                Some(seed) => llamatron_engine::realizer::SongRealizer::new(
                    document.get_setlist(),
                    document.song(),
                    Some(seed),
                )
                .render()
                .map_err(|_| "the render was refused".to_string())?,
            };
            Ok((document, grid))
        })
        .and_then(|(document, grid)| {
            llamatron_tracker::playback::wav::export(&document, &grid, std::path::Path::new(out))
        });
    match exported {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

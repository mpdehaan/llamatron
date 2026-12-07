// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a set of songs the song wizard makes, one for each of a few seeds, each subgenre's to a set of its own in
//! `output/previews/song_wizard_design/`, so that they can be opened and heard before the wizard's page exists. With
//! seeds named on the command line, it makes those; otherwise the first four.

mod chorus_trial;
mod names;

use std::path::Path;
use std::process::ExitCode;

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::characters::SPACE;
use llamatron_names::fill;
use llamatron_strings::named;
use llamatron_tracker::document::Document;
use llamatron_wizard::chart::Choices;
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::Subgenre;

use crate::chorus_trial::write_chorus_trial;
use crate::names::{
    CHORUS_TRIAL_WORD, FILE_NAME_JOIN, FIRST_SEEDS, PREVIEW_FOLDER, SET_FILE, SONG_NAME, WROTE,
};

/// The seeds named on the command line, or the first four where none is.
fn seeds() -> Result<Vec<i64>, String> {
    let named: Vec<String> = std::env::args().skip(1).collect();
    if named.is_empty() {
        return Ok(FIRST_SEEDS.to_vec());
    }
    named
        .iter()
        .map(|seed| {
            seed.parse::<i64>()
                .map_err(|problem| format!("{seed}: {problem}"))
        })
        .collect()
}

/// A set holding a subgenre's song for each seed.
fn set_of(presets: &'static Subgenre, seeds: &[i64]) -> Result<Setlist, String> {
    let mut set = Setlist::empty().map_err(|problem| problem.message)?;
    for seed in seeds {
        let choices = Choices::new(presets, *seed);
        let fills = [
            (fill::NAME, presets.name.into()),
            (fill::NUMBER, (*seed).into()),
        ];
        set = make_song(&set, &choices, &named(SONG_NAME, &fills))?;
    }
    Ok(set)
}

/// Write each subgenre's set, and say where each went.
fn write_sets(seeds: &[i64]) -> Result<(), String> {
    std::fs::create_dir_all(PREVIEW_FOLDER).map_err(|problem| problem.to_string())?;
    for presets in SUBGENRES {
        let word = presets.name.replace(SPACE, &FILE_NAME_JOIN.to_string());
        let file = named(SET_FILE, &[(fill::NAME, word.into())]);
        let path = Path::new(PREVIEW_FOLDER).join(file);
        let mut document = Document::new(set_of(presets, seeds)?, None);
        document.save_as(&path)?;
        println!(
            "{}",
            named(WROTE, &[(fill::PATH, path.display().to_string().into())])
        );
    }
    Ok(())
}

/// The hook trial when the command line asks for it, with the subgenre it names; otherwise the subgenres' previews.
fn run() -> Result<(), String> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some(CHORUS_TRIAL_WORD) {
        return write_chorus_trial(arguments.get(1).map(String::as_str));
    }
    write_sets(&seeds()?)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

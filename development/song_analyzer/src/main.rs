// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Measures songs as they are heard, section by section, and prints a report of each (WIZ-60.34). With sets named on
//! the command line it measures every song in them; otherwise it makes each subgenre's songs for the first four seeds
//! in memory and measures those, with the Energy the wizard planned for each section. The parts flag adds each
//! section's table of parts.

mod grid;
mod heard;
mod measures;
mod names;
mod pitch;
mod report;
mod roles;

use std::path::Path;
use std::process::ExitCode;

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::fill;
use llamatron_strings::named;
use llamatron_tracker::document::Document;
use llamatron_wizard::chart::{Chart, Choices};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::make_song;

use crate::heard::hear;
use crate::measures::song::SongMeasure;
use crate::names::{FIRST_SEEDS, PARTS_FLAG, SONG_NAME};
use crate::report::{report, Detail};

/// What the command line asks for: how much to print, and the sets to measure, none meaning the wizard's songs.
struct Request {
    detail: Detail,
    sets: Vec<String>,
}

fn request() -> Request {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let detail = if arguments.iter().any(|argument| argument == PARTS_FLAG) {
        Detail::Parts
    } else {
        Detail::Sections
    };
    let sets = arguments
        .into_iter()
        .filter(|argument| argument != PARTS_FLAG)
        .collect();
    Request { detail, sets }
}

/// One song measured and its report printed.
fn print_report(
    document: &Document,
    planned_energy: Option<Vec<i64>>,
    detail: Detail,
) -> Result<(), String> {
    let heard = hear(document, planned_energy)?;
    for line in report(&heard, &SongMeasure::of(&heard), detail) {
        println!("{line}");
    }
    Ok(())
}

/// Every song of a set on disk, measured and reported.
fn report_set(path: &Path, detail: Detail) -> Result<(), String> {
    let mut document = Document::open(path)?;
    let songs: Vec<String> = document
        .setlist()
        .song_names()
        .iter()
        .map(|name| name.to_string())
        .collect();
    for song in songs {
        document.select_song(&song);
        print_report(&document, None, detail)?;
    }
    Ok(())
}

/// Each subgenre's song for each of the first seeds, made in memory, measured and reported.
fn report_wizard_songs(detail: Detail) -> Result<(), String> {
    for presets in SUBGENRES {
        for seed in FIRST_SEEDS {
            let choices = Choices::new(presets, seed);
            let fills = [
                (fill::NAME, presets.name.into()),
                (fill::NUMBER, seed.into()),
            ];
            let name = named(SONG_NAME, &fills);
            let set = make_song(
                &Setlist::empty().map_err(|problem| problem.message)?,
                &choices,
                &name,
            )?;
            let mut document = Document::new(set, None);
            document.select_song(&name);
            let planned = Chart::write(&choices)
                .sections
                .iter()
                .map(|section| section.energy)
                .collect();
            print_report(&document, Some(planned), detail)?;
        }
    }
    Ok(())
}

fn run(request: &Request) -> Result<(), String> {
    if request.sets.is_empty() {
        return report_wizard_songs(request.detail);
    }
    for set in &request.sets {
        report_set(Path::new(set), request.detail)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&request()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

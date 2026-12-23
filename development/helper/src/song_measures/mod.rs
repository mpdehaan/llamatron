// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Measures the songs the song wizard makes: sixty songs of a style, made from seeds as Apply makes them, and what
//! the plan of the wizard counts in them, each count beside the number to reach.

mod band;
mod changes;
mod constants;
mod contrast;
mod drums;
mod growth;
mod harmony;
mod heard;
mod hook;
mod making;
mod measure;
mod moments;
mod phrases;
mod ranges;
mod record;
mod registry;
mod report;
mod signs;
mod solos;
#[cfg(test)]
mod tests;
mod text;
mod variety;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::changes::SongChanges;
use self::constants::RECORD_EXTENSION;
use self::growth::GROWTH;
use self::making::songs_of;
use self::record::SongRecord;
use self::report::{group_rows, measure_list, style_report};
use self::text::{MSG_NAME_ONE_STYLE, MSG_NO_SUCH_STYLE, MSG_RECORD_FILE, MSG_SONGS_RECORDED};

/// How many songs of a style are made, from seeds 1 on.
const SONGS: i64 = 60;

/// Prints the measures of each style named, or of every style.
pub(crate) fn show_song_measures(arguments: &[String]) -> ExitCode {
    let styles = match styles_named(arguments) {
        Ok(styles) => styles,
        Err(problem) => return refuse(&problem),
    };
    for style in styles {
        match songs_of(style, SONGS) {
            Ok(songs) => println!("{}\n", style_report(&songs)),
            Err(problem) => return refuse(&problem),
        }
    }
    ExitCode::SUCCESS
}

/// Prints every measure by subject, what it counts and the number to reach.
pub(crate) fn show_measure_list(_: &[String]) -> ExitCode {
    println!("{}", measure_list());
    ExitCode::SUCCESS
}

/// The folder of the records of styles' songs, from the repository's top folder.
const RECORDS: &str = "development/comparisons/wizard_songs";

/// Records the songs of the style named, as they are now, in its file.
pub(crate) fn record_songs(arguments: &[String]) -> ExitCode {
    let recorded = only_style(arguments).and_then(|style| {
        let songs = songs_of(style, SONGS)?;
        let file = record_file(style);
        let write = fs::write(&file, SongRecord::from_songs(&songs).to_text());
        write.map_err(|error| in_file(&file, &error.to_string()))?;
        let shown = file.display().to_string();
        let said = [
            (fill::NAME, style.name.into()),
            (fill::COUNT, songs.songs.len().into()),
            (fill::FILE, shown.as_str().into()),
        ];
        Ok(named(MSG_SONGS_RECORDED, &said))
    });
    print_or_refuse(recorded)
}

/// Prints what changed in the songs of the style named since they were recorded, and how they grow now.
pub(crate) fn show_song_changes(arguments: &[String]) -> ExitCode {
    let report = only_style(arguments).and_then(|style| {
        let file = record_file(style);
        let text = fs::read_to_string(&file).map_err(|error| in_file(&file, &error.to_string()))?;
        let recorded = SongRecord::from_text(&text).map_err(|problem| in_file(&file, &problem))?;
        let songs = songs_of(style, SONGS)?;
        let changes = SongChanges::between(&recorded, &SongRecord::from_songs(&songs));
        Ok([
            vec![changes.to_text(style.name)],
            group_rows(&GROWTH, &songs),
        ]
        .concat()
        .join("\n"))
    });
    print_or_refuse(report)
}

/// The file a style's songs are recorded in.
fn record_file(style: &Subgenre) -> PathBuf {
    let name = style.name.replace(' ', "_");
    Path::new(RECORDS)
        .join(name)
        .with_extension(RECORD_EXTENSION)
}

/// A problem with a file, named with the file.
fn in_file(file: &Path, problem: &str) -> String {
    let file = file.display().to_string();
    named(
        MSG_RECORD_FILE,
        &[
            (fill::FILE, file.as_str().into()),
            (fill::PROBLEM, problem.into()),
        ],
    )
}

fn only_style(arguments: &[String]) -> Result<&'static Subgenre, String> {
    match arguments {
        [name] => style_named(name),
        _ => Err(MSG_NAME_ONE_STYLE.to_string()),
    }
}

fn print_or_refuse(report: Result<String, String>) -> ExitCode {
    match report {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(problem) => refuse(&problem),
    }
}

fn refuse(problem: &str) -> ExitCode {
    eprintln!("{problem}");
    ExitCode::FAILURE
}

/// The styles with the names given, every style where none is; or why there is none of a name.
fn styles_named(names: &[String]) -> Result<Vec<&'static Subgenre>, String> {
    if names.is_empty() {
        return Ok(SUBGENRES.to_vec());
    }
    names.iter().map(|name| style_named(name)).collect()
}

fn style_named(name: &str) -> Result<&'static Subgenre, String> {
    let found = SUBGENRES.iter().find(|style| style.name == name);
    found.copied().ok_or_else(|| {
        let styles = SUBGENRES.map(|style| style.name).join(", ");
        named(
            MSG_NO_SUCH_STYLE,
            &[
                (fill::NAME, name.into()),
                (fill::CHOICES, styles.as_str().into()),
            ],
        )
    })
}

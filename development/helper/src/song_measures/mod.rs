// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Measures the songs the song wizard makes: sixty songs of a style, made from seeds as Apply makes them, and what
//! the plan of the wizard counts in them, each count beside the number to reach.

mod averages;
mod band;
mod bass_report;
mod changes;
mod constants;
mod contrast;
mod drums;
mod growth;
mod harmony;
mod heard;
mod hook;
mod joins;
mod level_report;
mod loudness;
mod making;
mod measure;
mod moments;
mod phrases;
mod player_levels;
mod record;
mod registry;
mod report;
mod signs;
mod solos;
mod song_notes;
#[cfg(test)]
mod tests;
mod text;
mod variety;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_document::Document;
use llamatron_engine::realizer::SongRealizer;
use llamatron_exporters::error::ExportError;
use llamatron_exporters::wav;
use llamatron_math::Rational;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::SongToRender;
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::averages::style_averages;
use self::changes::SongChanges;
use self::constants::RECORD_EXTENSION;
use self::growth::GROWTH;
use self::level_report::level_report;
use self::making::{made_set, song_of, songs_of, Listening};
use self::record::SongRecord;
use self::report::{group_rows, measure_list, style_report};
use self::song_notes::song_notes;
use self::text::{
    MSG_NAME_COUNT_AND_STYLES, MSG_NAME_ONE_STYLE, MSG_NAME_SONG_AND_FILE, MSG_NAME_STYLE_AND_SEED,
    MSG_NO_SUCH_STYLE, MSG_RECORD_FILE, MSG_SONGS_RECORDED, MSG_SONG_WRITTEN,
};

/// How many songs of a style are made, from seeds 1 on.
const SONGS: i64 = 60;

/// Prints the measures of each style named, or of every style.
pub(crate) fn show_wizard_song_measures(arguments: &[String]) -> ExitCode {
    let styles = match styles_named(arguments) {
        Ok(styles) => styles,
        Err(problem) => return refuse(&problem),
    };
    for style in styles {
        match songs_of(style, SONGS, Listening::Notes) {
            Ok(songs) => println!("{}\n", style_report(&songs)),
            Err(problem) => return refuse(&problem),
        }
    }
    ExitCode::SUCCESS
}

/// Plays songs of each style named, or of every style, offline, as many of each as the first argument says, and prints
/// how loud they are as heard.
pub(crate) fn show_song_levels(arguments: &[String]) -> ExitCode {
    let Some((Ok(count), names)) = arguments
        .split_first()
        .map(|(count, names)| (Rational::parse_whole::<i64>(count), names))
    else {
        return refuse(MSG_NAME_COUNT_AND_STYLES);
    };
    let reports = styles_named(names).and_then(|styles| {
        for style in styles {
            println!(
                "{}\n",
                level_report(&songs_of(style, count, Listening::Sound)?)
            );
        }
        Ok(())
    });
    reports.map_or_else(|problem| refuse(&problem), |()| ExitCode::SUCCESS)
}

/// Writes one song of a style as a WAV file, as a person exports it.
pub(crate) fn generate_song_wav(arguments: &[String]) -> ExitCode {
    let [name, seed, file] = arguments else {
        return refuse(MSG_NAME_SONG_AND_FILE);
    };
    let written = style_named(name).and_then(|style| {
        let seed: i64 =
            Rational::parse_whole(seed).map_err(|_| MSG_NAME_SONG_AND_FILE.to_string())?;
        let document = Document::new(made_set(&WizardChoices::new(style, seed))?, None);
        let realizer = SongRealizer::new(document.setlist(), document.song(), Some(seed));
        let grid = realizer.render().map_err(|error| error.to_string())?;
        let song = SongToRender::new(&document, &grid, seed);
        wav::export(&song, Path::new(file), &ExportProgress::default())
            .map_err(ExportError::into_message)?;
        let said = [
            (fill::NAME, style.name.into()),
            (fill::NUMBER, seed.into()),
            (fill::FILE, file.as_str().into()),
        ];
        Ok(named(MSG_SONG_WRITTEN, &said))
    });
    print_or_refuse(written)
}

/// Prints one song of a style as notes to read.
pub(crate) fn show_wizard_song_notes(arguments: &[String]) -> ExitCode {
    let [name, seed] = arguments else {
        return refuse(MSG_NAME_STYLE_AND_SEED);
    };
    let notes = style_named(name).and_then(|style| {
        let seed = Rational::parse_whole(seed).map_err(|_| MSG_NAME_STYLE_AND_SEED.to_string())?;
        let song = song_of(style, seed, Listening::Notes)?;
        Ok(song_notes(style.name, &song))
    });
    print_or_refuse(notes)
}

/// Prints the averages of the songs of the style named.
pub(crate) fn show_wizard_subgenre_averages(arguments: &[String]) -> ExitCode {
    let songs = only_style(arguments).and_then(|style| songs_of(style, SONGS, Listening::Notes));
    print_or_refuse(songs.map(|songs| style_averages(&songs)))
}

/// Prints every measure by subject, what it counts and the number to reach.
pub(crate) fn show_wizard_measure_list(_: &[String]) -> ExitCode {
    println!("{}", measure_list());
    ExitCode::SUCCESS
}

/// The folder of the records of styles' songs, from the repository's top folder.
const RECORDS: &str = "development/comparisons/wizard_songs";

/// Records the songs of the style named, as they are now, in its file.
pub(crate) fn record_songs(arguments: &[String]) -> ExitCode {
    let recorded = only_style(arguments).and_then(|style| {
        let songs = songs_of(style, SONGS, Listening::Notes)?;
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
        let songs = songs_of(style, SONGS, Listening::Notes)?;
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

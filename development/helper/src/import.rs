// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The import step: the choices a MIDI file is imported with, and what it becomes.

use llamatron_core::data::Data;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_exporters::midi;
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::data::json::json_written;
use llamatron_tracker::constants::spec;

use super::edits::rational_text;
use super::renders::NEW_SET;
use super::{LONGEST_LONGEST_PATTERN, QUARTER, SHORTEST_LONGEST_PATTERN, SIXTEENTH};

/// What importing each MIDI file a path stands for into a new set makes, as JSON: the file itself, or each song of a set
/// as its whole-song MIDI export.
/// What the import dialog shows of one MIDI file under each of its choices changed in turn: what the file holds, and for
/// each choice the song's data and what the import makes and warns; and the import with unique names off into a set that
/// holds the file's song already, so that its patterns are shared.
pub(super) fn import_choices(
    import: &llamatron_importers::import::MidiImport,
    name: &str,
    new_set: &llamatron_model::objects::setlist::Setlist,
) -> Result<Data, String> {
    use llamatron_importers::import::ImportChoices;
    let found = import.found();
    let shown = Data::List(vec![
        Data::Whole(found.tracks as i128),
        Data::Whole(found.bars as i128),
        found
            .time_signature
            .as_deref()
            .map_or(Data::Null, Data::text),
        Data::text(&found.tempo.as_written()),
        Data::List(
            found
                .keys
                .iter()
                .map(|key| Data::text(&llamatron_importers::writing::default_scale_name(key)))
                .collect(),
        ),
    ]);
    let mut changes: Vec<ImportChoices> = Vec::new();
    let start = ImportChoices::named(name);
    changes.push(start.clone());
    changes.push(ImportChoices {
        chords: false,
        ..start.clone()
    });
    changes.push(ImportChoices {
        controls: false,
        ..start.clone()
    });
    changes.push(ImportChoices {
        longest_pattern: SHORTEST_LONGEST_PATTERN,
        ..start.clone()
    });
    changes.push(ImportChoices {
        longest_pattern: LONGEST_LONGEST_PATTERN,
        ..start.clone()
    });
    changes.push(ImportChoices {
        step_size: Some(llamatron_math::Rational::new(1, SIXTEENTH)),
        ..start.clone()
    });
    changes.push(ImportChoices {
        step_size: Some(llamatron_math::Rational::new(1, QUARTER)),
        ..start.clone()
    });
    let mut tried = Vec::new();
    for choices in &changes {
        let made = import.imported(new_set, choices);
        tried.push(Data::List(vec![
            made.song.song.clone(),
            Data::Whole(made.tracks as i128),
            Data::Whole(made.patterns as i128),
            Data::Whole(made.scenes as i128),
            Data::whole(made.long_patterns),
            Data::List(
                // The last line, where a track is silent, says so: the recorded answers have no limit on FluidSynth's tracks.
                made.warnings[..made.warnings.len() - usize::from(made.song.silent > 0)]
                    .iter()
                    .map(|warning| Data::text(warning))
                    .collect(),
            ),
            Data::text(&rational_text(made.step_size)),
            Data::whole(made.song.shared),
        ]));
    }
    let first = import.imported(new_set, &start);
    let holding = llamatron_importers::writing::add_imported(new_set, &first.song)?;
    let again = import.imported(
        &holding,
        &ImportChoices {
            unique_names: false,
            ..start
        },
    );
    let mut names: Vec<String> = holding
        .items(file_format::SetSectionWords::PATTERNS)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    names.sort();
    tried.push(Data::List(vec![
        Data::text(&again.song.name),
        again.song.song.clone(),
        Data::Whole(again.patterns as i128),
        Data::whole(again.song.shared),
        Data::List(names.iter().map(|name| Data::text(name)).collect()),
    ]));
    Ok(Data::Map(vec![
        (Data::text(problem_keys::FOUND), shown),
        (Data::text(crate::screen_names::TRIED), Data::List(tried)),
    ]))
}

pub(super) fn imported(path: &str, text: &str) -> Result<String, String> {
    let file = std::path::Path::new(path);
    let stem = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    if path.ends_with(".mid") {
        inputs.push((
            stem,
            std::fs::read(file).map_err(|problem| problem.to_string())?,
        ));
    } else {
        let setlist = llamatron_model::objects::setlist::Setlist::read_text(text)
            .map_err(|problem| problem.message)?;
        for name in setlist.song_names() {
            let Some(song) = setlist.song(name) else {
                continue;
            };
            let grid = llamatron_engine::realizer::SongRealizer::new(
                &setlist,
                song,
                Some(COMPARISON_SEED),
            )
            .render()
            .map_err(|problem| format!("{problem:?}"))?;
            let base = format!("{stem}_{name}");
            let (_, bytes) = midi::song_file(&grid, &base, midi::SongFileKind::Plain)
                .map_err(|problem| format!("{problem:?}"))?;
            inputs.push((base, bytes));
        }
    }
    let new_set = llamatron_model::objects::setlist::Setlist::read_text(NEW_SET)
        .map_err(|problem| problem.message)?;
    let mut made = Vec::new();
    let first_input = inputs.first().cloned();
    for (name, bytes) in inputs {
        let entry = match llamatron_importers::import::imported(&bytes, &new_set, &name) {
            Err(_) => Data::Map(vec![(Data::text(problem_keys::REFUSED), Data::text(&name))]),
            Ok(song) => Data::Map(vec![
                (
                    Data::text(file_format::FileLayout::NAME),
                    Data::text(&song.name),
                ),
                (Data::text(spec::SONG), song.song),
                (
                    Data::text(file_format::SetSectionWords::PATTERNS),
                    Data::Map(
                        song.patterns
                            .into_iter()
                            .map(|(name, data)| (Data::text(&name), data))
                            .collect(),
                    ),
                ),
                (
                    Data::text(file_format::SetSectionWords::SCALES),
                    Data::Map(
                        song.scales
                            .into_iter()
                            .map(|(name, data)| (Data::text(&name), data))
                            .collect(),
                    ),
                ),
            ]),
        };
        made.push(entry);
    }
    if let Some((name, bytes)) = first_input {
        if let Ok(import) = llamatron_importers::import::MidiImport::new(&bytes) {
            made.push(import_choices(&import, &name, &new_set)?);
        }
    }
    let mut out = String::new();
    json_written(&Data::List(made), &mut out);
    Ok(out)
}

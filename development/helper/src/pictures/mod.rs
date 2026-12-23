// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument written with each part's rows and pictures: a preset of a type of the built-in synth, or the
//! instrument of a track of a set; and how long each picture takes.

mod timing;
mod written;

use std::path::Path;
use std::process::ExitCode;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_model::addresses::TrackRef;
use llamatron_model::file::data::json::json_laid_out;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::settings::TEMPO;
use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::page_object::PageObject;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::drawn_part::DrawnAt;

pub(crate) use self::timing::show_picture_times;
use self::written::instrument_data;
use crate::text::{
    ERR_NO_PRESET, ERR_NO_TRACK_IN_SET, ERR_SHOW_PICTURES_ARGUMENTS, MSG_SHOW_PICTURES_ARGUMENTS,
};
use crate::MISUSED;

/// The sample rate that the pictures are worked out at, in hertz.
const RATE: f64 = 48_000.0;

/// Prints an instrument's parts, their rows and their pictures as JSON: a type and one of its presets named, or a set's
/// file and one of its tracks.
pub(crate) fn show_pictures(arguments: &[String]) -> ExitCode {
    let [from, name] = arguments else {
        let taken = [(fill::ARGUMENTS, MSG_SHOW_PICTURES_ARGUMENTS.into())];
        eprintln!("{}", named(ERR_SHOW_PICTURES_ARGUMENTS, &taken));
        return ExitCode::from(MISUSED);
    };
    let file = Path::new(from);
    let written = if file.is_file() {
        track_data(file, name)
    } else {
        preset_data(from, name)
    };
    match written {
        Ok(data) => {
            println!("{}", json_laid_out(&data));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// The instrument of a track of a set's first song, by the track's name.
fn track_data(file: &Path, name: &str) -> Result<Data, String> {
    let document = Document::open(file).map_err(|error| error.to_string())?;
    let song = document.song();
    let mut tracks = song
        .tracks()
        .iter()
        .map(|track| TrackRef { id: track.id() });
    let track = tracks.find(|track| song.track_name(track.id) == name);
    let data =
        track.and_then(|track| instrument_data(document.scope(), track, None, drawn_at(&document)));
    data.ok_or_else(|| named(ERR_NO_TRACK_IN_SET, &[(fill::NAME, name.into())]))
}

/// The instrument of a new set's track that plays a preset, by the preset's type and name.
fn preset_data(kind: &str, name: &str) -> Result<Data, String> {
    let refused = || {
        let names = [(fill::KIND, kind.into()), (fill::NAME, name.into())];
        named(ERR_NO_PRESET, &names)
    };
    let preset = oscillators::presets(kind)
        .iter()
        .find(|preset| preset.name() == name)
        .ok_or_else(refused)?;
    let mut document = Document::new_set().map_err(|error| error.to_string())?;
    let track = add_preset_track(&mut document, kind, preset).ok_or_else(refused)?;
    let at = drawn_at(&document);
    instrument_data(document.scope(), track, Some(preset.name()), at).ok_or_else(refused)
}

/// Adds a track that plays a preset of a type of oscillators, of the first type of track that takes them.
fn add_preset_track(document: &mut Document, kind: &str, preset: &SoundPreset) -> Option<TrackRef> {
    let takes = |track: &&TrackType| oscillators::is_taken(kind, track.takes());
    let track = NewTrack {
        name: preset.name(),
        place: None,
        kind: *TrackType::ALL.iter().find(takes)?,
    };
    let mut instrument = Instrument::starting(track.kind);
    instrument.load_preset(preset);
    let song = document.current_song_name().to_string();
    let mut added = None;
    document.change_set(|set| {
        added = set
            .song_mut(&song)
            .map(|song| song.add_track(&track, instrument));
    });
    added.map(|id| TrackRef { id })
}

/// The instruments of the tracks of a document's current song, each with its track's name.
fn track_instruments(document: &Document) -> Vec<(String, Instrument)> {
    let (scope, song) = (document.scope(), document.song());
    let of_track = |track: TrackRef| {
        let key = PageObject::Instrument(track).instrument_key(scope)?;
        Some((
            song.track_name(track.id),
            scope.setlist().instrument(&key)?.clone(),
        ))
    };
    song.tracks()
        .iter()
        .filter_map(|track| of_track(TrackRef { id: track.id() }))
        .collect()
}

/// What the pictures of a document's current song are worked out at.
fn drawn_at(document: &Document) -> DrawnAt {
    DrawnAt {
        rate: RATE,
        tempo: document.song().get(&TEMPO).to_float(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::pictures as keys;

    /// The test sounds: a track for each part that no preset uses, and one for each engine.
    const TEST_SOUNDS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../src/tests/data/sounds/parts_no_preset_uses.yml"
    );

    /// The parts of a written instrument, each with its name and whether it has pictures.
    fn parts(written: &Data) -> Vec<(String, bool)> {
        let parts = written
            .get(keys::PARTS)
            .and_then(Data::as_list)
            .expect("its parts");
        let of_part = |part: &Data| {
            let name = part
                .get(keys::NAME)
                .and_then(Data::as_str)
                .expect("a name")
                .to_string();
            let pictures = part
                .get(keys::PICTURES)
                .and_then(Data::as_list)
                .expect("its pictures");
            (name, !pictures.is_empty())
        };
        parts.iter().map(of_part).collect()
    }

    /// Every preset of every type is written with its oscillators first and a picture of one part at least.
    #[test]
    fn every_preset_is_written_with_its_parts() {
        for entry in oscillators::REGISTRY {
            for preset in oscillators::presets(entry.name) {
                let written = preset_data(entry.name, preset.name()).expect("a preset");
                let kind = written.get(keys::TYPE).and_then(Data::as_str);
                assert_eq!(kind, Some(entry.name), "{}", preset.name());
                let parts = parts(&written);
                assert!(
                    parts.iter().any(|(_, is_drawn)| *is_drawn),
                    "{}: {parts:?}",
                    preset.name()
                );
            }
        }
    }

    /// Every track of the test sounds is written, those that the built-in synth plays with each effect drawn.
    #[test]
    fn every_track_of_a_set_is_written_by_its_name() {
        let file = Path::new(TEST_SOUNDS);
        let document = Document::open(file).expect("the test sounds");
        for (name, instrument) in track_instruments(&document) {
            let parts = parts(&track_data(file, &name).expect("a track"));
            let is_drawn = parts.iter().any(|(_, is_drawn)| *is_drawn);
            assert_eq!(is_drawn, instrument.is_built_in(), "{name}: {parts:?}");
        }
        assert!(track_data(file, "no such track").is_err());
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every setting a page can write is played by the render: each setting of every object's table, written one at a time into
//! the small set, and the set's song rendered, which fails on a setting the render refuses.

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{AccompanimentStyle, AccompanimentWords};
use llamatron_model::objects::generators::accompaniment::KEYS_BAND_SWITCH;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::small_set::{samples, set_with, set_with_all, SettingLevel};

/// The settings whose value the small set refuses for what the set itself holds, not for a setting the render cannot play:
/// a loop on the scene's only clip leaves the scene no end, a drum pattern's steps are drum notes and a kit pattern's are
/// hits, never degrees, and a morph's style is refused without the pattern it morphs into, which the morph's own tests
/// write together.
const REFUSED_BY_THE_SMALL_SET: [(&str, &str); 3] = [
    ("Clip", file_format::ClipSlotWords::LOOP),
    ("Pattern", file_format::TrackWords::TRACK_TYPE),
    ("Clip", file_format::ClipSlotWords::MORPH_STYLE),
];

/// Why a setting written alone does not play: the set does not read, or its song does not render; None where it plays.
fn unplayed(place: SettingLevel, name: &'static str, value: &Data) -> Option<String> {
    let setlist = match Setlist::read_data(set_with(place, name, value)) {
        Ok(setlist) => setlist,
        Err(problem) => {
            return Some(format!("{place:?} {name}: the set does not read: {}", problem.message))
        }
    };
    let song = setlist.song(spec::SONG)?;
    let rendered = SongRealizer::new(&setlist, song, Some(TEST_SEED)).render();
    rendered.err().map(|problem| format!("{place:?} {name}: {problem:?}"))
}

/// Each setting written alone into the small set plays: the set reads and its song renders.
#[test]
fn every_setting_plays() {
    let refused: Vec<String> = samples()
        .into_iter()
        .filter(|(place, name, _)| {
            !REFUSED_BY_THE_SMALL_SET.contains(&(format!("{place:?}").as_str(), *name))
        })
        .filter_map(|(place, name, value)| unplayed(place, name, &value))
        .collect();
    assert!(refused.is_empty(), "settings that do not play:\n{}", refused.join("\n"));
}

/// Each Style an Accompaniment offers plays, written with the Mode that shows it: the set reads and its song renders.
#[test]
fn every_accompaniment_style_plays_in_keys_band_mode() {
    let place = SettingLevel::Generator(generators::ACCOMPANIMENT);
    let mut refused = Vec::new();
    for &style in AccompanimentStyle::ALL {
        let settings = [
            (KEYS_BAND_SWITCH.name(), Data::Bool(true)),
            (AccompanimentWords::MODE, Data::text(generators::KEYS_BAND)),
            (AccompanimentWords::STYLE, Data::text(style.word())),
        ];
        let setlist = match Setlist::read_data(set_with_all(place, &settings)) {
            Ok(setlist) => setlist,
            Err(problem) => {
                refused.push(format!("{style:?}: the set does not read: {}", problem.message));
                continue;
            }
        };
        let song = setlist.song(spec::SONG).expect("the small set's song");
        if let Err(problem) = SongRealizer::new(&setlist, song, Some(TEST_SEED)).render() {
            refused.push(format!("{style:?}: {problem:?}"));
        }
    }
    assert!(refused.is_empty(), "styles that do not play:\n{}", refused.join("\n"));
}

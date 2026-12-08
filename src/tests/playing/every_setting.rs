// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every setting a page can write is played by the render: each setting of every object's table, written one at a time into
//! a small set, and the set's song rendered, which fails on a setting the render refuses. A setting whose value a small set
//! cannot hold, a name of something or a list of cells, is checked where its own feature is tested.

use llamatron_engine::realizer::SongRealizer;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::{
    Described, Plain, Setting, CLIP_SLOT, INSTRUMENT, PATTERN, SCENE, SONG, TRACK,
};
use llamatron_model::values::tables::note::NoteName;
use llamatron_names::file_format::{AccompanimentSetting, AccompanimentStyle};
use llamatron_names::{file_format, generator_names, problem_keys, spec};
use llamatron_tests::test_names;

/// What the small set names its things, and the seed it renders with.
const SCALE: &str = "C Major";
const SEED: i64 = 7;
/// The pattern's steps and the degrees they play.
const STEPS: i128 = 4;
const DEGREES: [i128; 4] = [1, 2, 3, 4];
/// A length every length setting takes, a quarter note.
const A_QUARTER: &str = "1/4";

/// The settings whose value the small set refuses for what the set itself holds, not for a setting the render cannot play:
/// a loop on the scene's only clip leaves the scene no end, a drum pattern's steps are drum notes and a kit pattern's are
/// hits, never degrees, and a morph's style is refused without the pattern it morphs into, which the morph's own tests
/// write together.
const REFUSED_BY_THE_SMALL_SET: [(&str, &str); 4] = [
    ("Clip", file_format::ClipSlotSetting::LOOP),
    ("Pattern", file_format::PatternSetting::DRUM),
    ("Pattern", file_format::PatternSetting::KIT),
    ("Clip", file_format::ClipSlotSetting::MORPH_STYLE),
];

/// Where a setting is written in the small set: on the song, its track, its scene, its clip, its pattern, its instrument, or
/// a generator its clip runs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Song,
    Track,
    Scene,
    Clip,
    Pattern,
    Instrument,
    Generator(&'static str),
}

/// A value a setting of its kind takes, or None for a kind a small set cannot fill without the thing it names.
fn sample(setting: &Setting) -> Option<Data> {
    match setting.described {
        Described::Flag { .. } => Some(Data::Bool(true)),
        // The top of a range is written at its highest, so that it stays above the range's bottom left at its default.
        Described::WholeNumber {
            highest: Some(highest),
            ..
        } if setting.name.starts_with(spec::HIGHEST) => Some(Data::whole(highest)),
        Described::WholeNumber {
            lowest, highest, ..
        } => {
            let value = lowest
                .unwrap_or(1)
                .max(highest.map_or(1, |most| most.min(1)));
            Some(Data::whole(value))
        }
        Described::Choice { choices, .. } => choices.iter().find_map(|choice| match choice {
            Plain::Text(text) => Some(Data::text(text)),
            Plain::Whole(whole) => Some(Data::whole(*whole)),
            _ => None,
        }),
        Described::TimeLength { .. } => Some(Data::text(A_QUARTER)),
        _ => None,
    }
}

/// The settings written at one place, in the small set.
struct Written<'v> {
    place: Place,
    settings: &'v [(&'static str, Data)],
}

impl Written<'_> {
    /// An object's settings as its file writes them, with the settings written among them where the object is their
    /// place.
    fn in_part(&self, mut pairs: Vec<(&'static str, Data)>, part: Place) -> Data {
        if self.place == part {
            pairs.extend(self.settings.iter().cloned());
        }
        Data::map_of(pairs)
    }
}

/// The small set as its file lays it out, with one setting written at a place.
fn set_with(place: Place, name: &'static str, value: &Data) -> Data {
    set_with_all(place, &[(name, value.clone())])
}

/// The small set as its file lays it out, with settings written at a place.
fn set_with_all(place: Place, settings: &[(&'static str, Data)]) -> Data {
    let written = Written { place, settings };
    let mut set = vec![
        (
            file_format::Section::SCALES,
            Data::List(vec![a_major_scale()]),
        ),
        (
            file_format::Section::PATTERNS,
            Data::List(vec![the_pattern(&written)]),
        ),
    ];
    if let Place::Generator(kind) = place {
        let generator = written.in_part(the_generator(kind), place);
        set.push((
            file_format::FileLayout::GENERATORS,
            Data::List(vec![generator]),
        ));
    }
    set.push((
        file_format::Section::SONGS,
        Data::List(vec![the_song(&written)]),
    ));
    Data::map_of(set)
}

/// The set's one scale, C major.
fn a_major_scale() -> Data {
    Data::map_of(vec![
        (file_format::FileLayout::NAME, Data::text(SCALE)),
        (file_format::ScaleSetting::ROOT, Data::text(NoteName::C)),
        (
            file_format::ScaleSetting::TYPE,
            Data::text(file_format::Quality::MAJOR),
        ),
    ])
}

/// The set's one pattern, of degrees.
fn the_pattern(written: &Written<'_>) -> Data {
    let degrees = Data::List(DEGREES.iter().map(|degree| Data::Whole(*degree)).collect());
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::TUNE)),
        (file_format::PatternSetting::STEPS, Data::Whole(STEPS)),
        (file_format::Row::DEGREE, degrees),
    ];
    written.in_part(pairs, Place::Pattern)
}

/// A generator of a kind, by its name.
fn the_generator(kind: &'static str) -> Vec<(&'static str, Data)> {
    vec![
        (
            file_format::FileLayout::NAME,
            Data::text(problem_keys::TRIED),
        ),
        (file_format::FileLayout::KIND, Data::text(kind)),
    ]
}

/// The set's one song: its track, and its scene playing the track's clip.
fn the_song(written: &Written<'_>) -> Data {
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(spec::SONG)),
        (file_format::SongSetting::SCALE, Data::text(SCALE)),
        (
            file_format::Section::TRACKS,
            Data::List(vec![the_track(written)]),
        ),
        (
            file_format::Section::SCENES,
            Data::List(vec![the_scene(written)]),
        ),
    ];
    written.in_part(pairs, Place::Song)
}

/// The song's one track and its instrument.
fn the_track(written: &Written<'_>) -> Data {
    let instrument = written.in_part(Vec::new(), Place::Instrument);
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::LEAD)),
        (file_format::TrackSetting::INSTRUMENT, instrument),
    ];
    written.in_part(pairs, Place::Track)
}

/// The song's one scene, holding the track's clip.
fn the_scene(written: &Written<'_>) -> Data {
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::ONE)),
        (
            file_format::FileLayout::CLIPS,
            Data::List(vec![the_clip(written)]),
        ),
    ];
    written.in_part(pairs, Place::Scene)
}

/// The scene's clip, playing the pattern on the track, and running the generator where the setting is a generator's.
fn the_clip(written: &Written<'_>) -> Data {
    let mut pairs = vec![
        (file_format::FileLayout::TRACK, Data::text(test_names::LEAD)),
        (
            file_format::ClipSlotSetting::PATTERN,
            Data::text(test_names::TUNE),
        ),
    ];
    if let Place::Generator(_) = written.place {
        let named = Data::map_of(vec![(
            file_format::FileLayout::NAME,
            Data::text(problem_keys::TRIED),
        )]);
        pairs.push((file_format::FileLayout::GENERATORS, Data::List(vec![named])));
    }
    written.in_part(pairs, Place::Clip)
}

/// The tables of every object and generator, by where their settings are written.
fn tables() -> Vec<(Place, &'static [Setting])> {
    let mut tables = vec![
        (Place::Song, SONG),
        (Place::Track, TRACK),
        (Place::Scene, SCENE),
        (Place::Clip, CLIP_SLOT),
        (Place::Pattern, PATTERN),
        (Place::Instrument, INSTRUMENT),
    ];
    for entry in GENERATOR_REGISTRY {
        if let Some(table) =
            llamatron_model::objects::generators::generator_setting_table(entry.name)
        {
            tables.push((Place::Generator(entry.name), table));
        }
    }
    tables
}

/// Each setting written alone into the small set plays: the set reads and its song renders.
#[test]
fn every_setting_plays() {
    let mut refused = Vec::new();
    for (place, table) in tables() {
        for setting in table {
            let Some(value) = sample(setting) else {
                continue;
            };
            let place_name = format!("{place:?}");
            if REFUSED_BY_THE_SMALL_SET.contains(&(place_name.as_str(), setting.name)) {
                continue;
            }
            let data = set_with(place, setting.name, &value);
            let setlist = match Setlist::read_data(data) {
                Ok(setlist) => setlist,
                Err(problem) => {
                    refused.push(format!(
                        "{place:?} {}: the set does not read: {}",
                        setting.name, problem.message
                    ));
                    continue;
                }
            };
            let Some(song) = setlist.song(spec::SONG) else {
                continue;
            };
            if let Err(problem) = SongRealizer::new(&setlist, song, Some(SEED)).render() {
                refused.push(format!("{place:?} {}: {problem:?}", setting.name));
            }
        }
    }
    assert!(
        refused.is_empty(),
        "settings that do not play:\n{}",
        refused.join("\n")
    );
}

/// Each Style an Accompaniment offers plays, written with the Mode that shows it: the set reads and its song renders.
#[test]
fn every_accompaniment_style_plays_in_keys_band_mode() {
    let place = Place::Generator(generator_names::ACCOMPANIMENT);
    let mut refused = Vec::new();
    for style in AccompanimentStyle::ALL {
        let settings = [
            (
                AccompanimentSetting::MODE,
                Data::text(generator_names::KEYS_BAND),
            ),
            (AccompanimentSetting::STYLE, Data::text(style.word())),
        ];
        let setlist = match Setlist::read_data(set_with_all(place, &settings)) {
            Ok(setlist) => setlist,
            Err(problem) => {
                refused.push(format!(
                    "{style:?}: the set does not read: {}",
                    problem.message
                ));
                continue;
            }
        };
        let song = setlist.song(spec::SONG).expect("the small set's song");
        if let Err(problem) = SongRealizer::new(&setlist, song, Some(SEED)).render() {
            refused.push(format!("{style:?}: {problem:?}"));
        }
    }
    assert!(
        refused.is_empty(),
        "styles that do not play:\n{}",
        refused.join("\n")
    );
}

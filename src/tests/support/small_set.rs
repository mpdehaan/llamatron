// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The small set every setting a page can write is written into, one at a time: a song of one track, one scene and the
//! clip the track plays in it, a pattern and a generator, with a value for each setting of every object's table. A
//! setting whose value a small set cannot hold, a name of something or a list of cells, is checked where its own feature
//! is tested.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::AllowedValues;
use llamatron_core::editing::described::{HasLayout, ObjectSetting};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::settings::Settings;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;

use crate::test_names;

/// What the small set names its things.
const SCALE: &str = "C Major";
/// The ids the small set gives its one track and its one scene.
const TRACK_ID: i128 = 1;
const SCENE_ID: i128 = 1;
/// The pattern's steps and the degrees they play.
const STEPS: i128 = 4;
const DEGREES: [i128; 4] = [1, 2, 3, 4];
/// A length every length setting takes, a quarter note.
const A_QUARTER: &str = "1/4";

/// Where a setting is written in the small set: on the set, its song, its track, its scene, its clip, its pattern, its
/// instrument, or a generator its clip runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingLevel {
    Set,
    Song,
    Track,
    Scene,
    Clip,
    Pattern,
    Instrument,
    Generator(&'static str),
}

/// One setting written alone into the small set: where, its file key, and the value it is written at.
pub type SettingSample = (SettingLevel, &'static str, Data);

/// The settings written at one place, in the small set.
struct PlacedSettings<'v> {
    place: SettingLevel,
    settings: &'v [(&'static str, Data)],
}

impl PlacedSettings<'_> {
    /// An object's settings as its file writes them, with the settings written among them where the object is their
    /// place.
    fn in_part(&self, mut pairs: Vec<(&'static str, Data)>, part: SettingLevel) -> Data {
        if self.place == part {
            pairs.extend(self.settings.iter().cloned());
        }
        Data::map_of(pairs)
    }
}

/// The small set as its file lays it out, with one setting written at a place.
pub fn set_with(place: SettingLevel, name: &'static str, value: &Data) -> Data {
    set_with_all(place, &[(name, value.clone())])
}

/// The small set as its file lays it out, with settings written at a place.
pub fn set_with_all(place: SettingLevel, settings: &[(&'static str, Data)]) -> Data {
    let written = PlacedSettings { place, settings };
    let mut set = vec![
        (file_format::SetSectionWords::SCALES, Data::List(vec![a_major_scale()])),
        (file_format::SetSectionWords::PATTERNS, Data::List(vec![the_pattern(&written)])),
    ];
    if let SettingLevel::Generator(kind) = place {
        let generator = written.in_part(the_generator(kind), place);
        set.push((file_format::FileLayout::GENERATORS, Data::List(vec![generator])));
    }
    set.push((file_format::SetSectionWords::SONGS, Data::List(vec![the_song(&written)])));
    written.in_part(set, SettingLevel::Set)
}

/// The set's one scale, C major.
fn a_major_scale() -> Data {
    Data::map_of(vec![
        (file_format::FileLayout::NAME, Data::text(SCALE)),
        (file_format::ScaleWords::ROOT, Data::text(NoteName::C)),
        (file_format::ScaleWords::TYPE, Data::text(file_format::ChordQualityWords::MAJOR)),
    ])
}

/// The set's one pattern, of degrees.
fn the_pattern(written: &PlacedSettings<'_>) -> Data {
    let degrees = Data::List(DEGREES.iter().map(|degree| Data::Whole(*degree)).collect());
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::TUNE)),
        (file_format::PatternWords::STEPS, Data::Whole(STEPS)),
        (file_format::PatternRowWords::DEGREE, degrees),
    ];
    written.in_part(pairs, SettingLevel::Pattern)
}

/// A generator of a kind, by its name.
fn the_generator(kind: &'static str) -> Vec<(&'static str, Data)> {
    vec![
        (file_format::FileLayout::NAME, Data::text(test_names::TRIED)),
        (file_format::FileLayout::KIND, Data::text(kind)),
    ]
}

/// The set's one song: its track, its scene, and the clip the track plays in the scene, each listed by the scene's
/// id, the track's id, then the clip.
fn the_song(written: &PlacedSettings<'_>) -> Data {
    let clip = Data::List(vec![Data::Whole(SCENE_ID), Data::Whole(TRACK_ID), the_clip(written)]);
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(spec::SONG)),
        (file_format::SongWords::SCALE, Data::text(SCALE)),
        (file_format::SetSectionWords::TRACKS, Data::List(vec![the_track(written)])),
        (file_format::SetSectionWords::SCENES, Data::List(vec![the_scene(written)])),
        (file_format::FileLayout::CLIPS, Data::List(vec![clip])),
    ];
    written.in_part(pairs, SettingLevel::Song)
}

/// The song's one track and its instrument.
fn the_track(written: &PlacedSettings<'_>) -> Data {
    let instrument = written.in_part(Vec::new(), SettingLevel::Instrument);
    let pairs = vec![
        (file_format::FileLayout::ID, Data::Whole(TRACK_ID)),
        (file_format::FileLayout::NAME, Data::text(test_names::LEAD)),
        (file_format::TrackWords::INSTRUMENT, instrument),
    ];
    written.in_part(pairs, SettingLevel::Track)
}

/// The song's one scene.
fn the_scene(written: &PlacedSettings<'_>) -> Data {
    let pairs = vec![
        (file_format::FileLayout::ID, Data::Whole(SCENE_ID)),
        (file_format::FileLayout::NAME, Data::text(test_names::ONE)),
    ];
    written.in_part(pairs, SettingLevel::Scene)
}

/// The clip, playing the pattern, and running the generator where the setting is a generator's.
fn the_clip(written: &PlacedSettings<'_>) -> Data {
    let patterns = Data::List(vec![Data::text(test_names::TUNE)]);
    let mut pairs = vec![(file_format::ClipSlotWords::PATTERNS, patterns)];
    if let SettingLevel::Generator(_) = written.place {
        let named =
            Data::map_of(vec![(file_format::FileLayout::NAME, Data::text(test_names::TRIED))]);
        pairs.push((file_format::FileLayout::GENERATORS, Data::List(vec![named])));
    }
    written.in_part(pairs, SettingLevel::Clip)
}

/// A value a described object's row offers, as the test writes it: a number at its lowest (held to 1 where that fits),
/// its first choice, on, or a quarter for a setting of text that takes it on an object with nothing set, such as a
/// length; None for any other text.
fn row_sample<O: Clone + 'static, C>(row: &ObjectSetting<O, C>, blank: &O) -> Option<Data> {
    match &row.allowed() {
        AllowedValues::Between(lowest, highest) => {
            Some(Data::whole((*lowest).max((*highest).min(1))))
        }
        AllowedValues::Listed(choices) => {
            choices.first().and_then(|choice| choice.value.clone().into_data())
        }
        AllowedValues::YesOrNo => Some(Data::Bool(true)),
        AllowedValues::Text => {
            let quarter = PlainValue::Text(A_QUARTER.to_string());
            let new = &mut blank.clone();
            row.value().store(new, &quarter).is_ok().then(|| Data::text(A_QUARTER))
        }
        _ => None,
    }
}

/// Each of an object's rows the test writes alone, at its place, with the value it is written at, a value of text tried
/// on the object with nothing set.
fn samples_of<O: Clone + 'static, C>(
    place: SettingLevel,
    rows: &[ObjectSetting<O, C>],
    blank: &O,
) -> Vec<SettingSample> {
    rows.iter().filter_map(|row| Some((place, row.file_key(), row_sample(row, blank)?))).collect()
}

/// Each of a described object's rows the test writes alone, at its place, with the value it is written at.
fn rows_samples<O: HasLayout<C>, C>(place: SettingLevel) -> Vec<SettingSample> {
    samples_of(place, &O::layout().into_settings(), &O::of(Settings::default()))
}

/// Each declared setting of every generator kind, with the value it is written at.
fn generator_samples() -> Vec<SettingSample> {
    let mut samples = Vec::new();
    for entry in GENERATOR_REGISTRY {
        let Some(blank) = GeneratorSettings::of_kind(entry.name) else { continue };
        if let Some(layout) = blank.layout() {
            let settings = layout.into_settings();
            samples.extend(samples_of(SettingLevel::Generator(entry.name), &settings, &blank));
        }
    }
    samples
}

/// Every setting written alone, by where it is written: each of the set's, the song's, the track's, the scene's, the
/// clip's, the pattern's, the instrument's and the generators' settings, with the value it is written at.
pub fn samples() -> Vec<SettingSample> {
    let mut samples = Vec::new();
    samples.extend(rows_samples::<Setlist, _>(SettingLevel::Set));
    samples.extend(rows_samples::<Song, _>(SettingLevel::Song));
    samples.extend(rows_samples::<Track, _>(SettingLevel::Track));
    samples.extend(rows_samples::<Scene, _>(SettingLevel::Scene));
    samples.extend(rows_samples::<ClipSlot, _>(SettingLevel::Clip));
    samples.extend(rows_samples::<Pattern, _>(SettingLevel::Pattern));
    samples.extend(rows_samples::<Instrument, _>(SettingLevel::Instrument));
    samples.extend(generator_samples());
    samples
}

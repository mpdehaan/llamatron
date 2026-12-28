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
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::clip::ClipContext;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::{GeneratorSettings, GeneratorSettingsContext};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::instrument::InstrumentContext;
use llamatron_model::objects::pattern::PatternContext;
use llamatron_model::objects::scene::SceneContext;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{Song, SongContext};
use llamatron_model::objects::track::TrackContext;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;

use crate::test_names::{self, unsampled};

/// What the small set names its things.
const SCALE: &str = "C Major";
/// The ids the small set gives its one track and its one scene.
const TRACK_ID: i128 = 1;
const SCENE_ID: i128 = 1;
/// The pattern's steps and the degrees they play.
const STEPS: i128 = 4;
const DEGREES: [i128; 4] = [1, 2, 3, 4];
/// A length every length setting takes, a quarter note, and a number every other one takes, such as a tempo.
const A_QUARTER: &str = "1/4";
const A_NUMBER: PlainValue = PlainValue::Whole(100);
/// The settings no single value the small set could hold stands for, by where each is written. Each is tested with its
/// own feature.
const WITHOUT_ONE_VALUE: [(SettingLevel, &[&str]); 10] = [
    (SettingLevel::Set, &unsampled::OF_THE_SET),
    (SettingLevel::Song, &unsampled::OF_A_SONG),
    (SettingLevel::Track, &unsampled::OF_A_TRACK),
    (SettingLevel::Scene, &unsampled::OF_A_SCENE),
    (SettingLevel::Clip, &unsampled::OF_A_CLIP),
    (SettingLevel::Instrument, &unsampled::OF_AN_INSTRUMENT),
    (SettingLevel::Generator(generators::CHORDS), &unsampled::OF_CHORDS),
    (SettingLevel::Generator(generators::ACCOMPANIMENT), &unsampled::OF_AN_ACCOMPANIMENT),
    (SettingLevel::Generator(generators::MUSICIAN), &unsampled::OF_A_MUSICIAN),
    (SettingLevel::Generator(generators::TIMING), &unsampled::OF_TIMING),
];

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

/// A value a described object's row offers where the object stands, as the test writes it: a number at its lowest (held
/// to 1 where that fits), its first choice, on, or for a setting of text the first of the texts and numbers it takes;
/// None where it takes none of them or offers no choice.
fn row_sample<O: Clone + 'static, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    around: &C,
) -> Option<Data> {
    let near_one = |lowest: i64, highest: i64| PlainValue::Whole(lowest.max(highest.min(1)));
    let sample = match &row.allowed() {
        AllowedValues::Between(lowest, highest) => Some(near_one(*lowest, *highest)),
        AllowedValues::Range(range) => {
            let range = range(object, around);
            Some(near_one(*range.start(), *range.end()))
        }
        allowed @ (AllowedValues::Listed(_) | AllowedValues::OneOf(_)) => {
            allowed.choices(object, around).into_iter().next().map(|choice| choice.value)
        }
        AllowedValues::YesOrNo => Some(PlainValue::Flag(true)),
        AllowedValues::Text => [PlainValue::Text(A_QUARTER.to_string()), A_NUMBER]
            .into_iter()
            .find(|value| row.value().store(&mut object.clone(), value).is_ok()),
    };
    sample.and_then(PlainValue::into_data)
}

/// Each of an object's rows the test writes alone, at its place, with the value it is written at where the object
/// stands; it fails where a row with none is not named among those no single value stands for, or one named has one.
fn samples_of<O: Clone + 'static, C>(
    place: SettingLevel,
    rows: &[ObjectSetting<O, C>],
    object: &O,
    around: &C,
) -> Vec<SettingSample> {
    let mut samples = Vec::new();
    let mut without: Vec<&str> = Vec::new();
    for row in rows {
        match row_sample(row, object, around) {
            Some(value) => samples.push((place, row.file_key(), value)),
            None => without.push(row.file_key()),
        }
    }
    let named = WITHOUT_ONE_VALUE.iter().find(|(named, _)| *named == place);
    let named = named.map_or(&[][..], |(_, names)| *names);
    assert_eq!(without, named, "{place:?}: the settings the small set has no value for");
    samples
}

/// Each of a described object's rows the test writes alone, at its place, with the value it is written at where the
/// object stands.
fn rows_samples<O: HasLayout<C> + Clone, C>(
    place: SettingLevel,
    object: &O,
    around: &C,
) -> Vec<SettingSample> {
    samples_of(place, &O::layout().into_settings(), object, around)
}

/// Each declared setting of every generator kind, with the value it is written at in a song.
fn generator_samples(song: &Song) -> Vec<SettingSample> {
    let mut samples = Vec::new();
    let around = GeneratorSettingsContext::new(Some(song));
    for entry in GENERATOR_REGISTRY {
        let generator = GeneratorSettings::of_kind(entry.name).expect("a registered generator");
        let settings = generator.layout().expect("its settings").into_settings();
        let place = SettingLevel::Generator(entry.name);
        samples.extend(samples_of(place, &settings, &generator, &around));
    }
    samples
}

/// Every setting written alone, by where it is written: each of the set's, the song's, the track's, the scene's, the
/// clip's, the pattern's, the instrument's and the generators' settings, with the value it is written at.
pub fn samples() -> Vec<SettingSample> {
    let nothing_more = [];
    let small = Setlist::read_data(set_with_all(SettingLevel::Set, &nothing_more));
    let set = &small.expect("the small set reads");
    let song = set.song(spec::SONG).expect("its song");
    let (track, scene) = (&song.tracks()[0], &song.scenes()[0]);
    let clip = scene.clip_slot(track.id()).expect("its clip");
    let pattern = set.pattern(test_names::TUNE).expect("its pattern");
    let global = GlobalSettings::new();
    let scope = ReadScope::new(set, &global, spec::SONG).expect("its song is there");
    let clip_place = ClipContext { set, song, scene: 0, track: track.id() };
    let instrument_place =
        InstrumentContext { song, track: track.id(), devices: global.midi_devices() };
    let pattern_place = PatternContext { scope, name: test_names::TUNE };
    let mut samples = rows_samples(SettingLevel::Set, set, &());
    samples.extend(rows_samples(SettingLevel::Song, song, &SongContext { set }));
    samples.extend(rows_samples(SettingLevel::Track, track, &TrackContext { set, song }));
    samples.extend(rows_samples(SettingLevel::Scene, scene, &SceneContext { set, song }));
    samples.extend(rows_samples(SettingLevel::Clip, clip, &clip_place));
    samples.extend(rows_samples(SettingLevel::Pattern, pattern, &pattern_place));
    samples.extend(rows_samples(
        SettingLevel::Instrument,
        track.own_instrument(),
        &instrument_place,
    ));
    samples.extend(generator_samples(song));
    samples
}

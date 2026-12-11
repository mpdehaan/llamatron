// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every setting a page can write is played by the render: each setting of every object's table, written one at a time into
//! a small set, and the set's song rendered, which fails on a setting the render refuses. A setting whose value a small set
//! cannot hold, a name of something or a list of cells, is checked where its own feature is tested.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::AllowedValues;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::settings::Settings;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{AccompanimentStyle, AccompanimentWords};
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::{Described, Plain, Setting};
use llamatron_model::values::tables::note::NoteName;
use llamatron_tests::test_names;
use llamatron_tracker::constants::spec;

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
    ("Clip", file_format::ClipSlotWords::LOOP),
    ("Pattern", file_format::PatternWords::DRUM),
    ("Pattern", file_format::PatternWords::KIT),
    ("Clip", file_format::ClipSlotWords::MORPH_STYLE),
];

/// Where a setting is written in the small set: on the song, its track, its scene, its clip, its pattern, its instrument, or
/// a generator its clip runs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SettingLevel {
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
        Described::WholeNumber { highest: Some(highest), .. }
            if setting.name.starts_with(spec::HIGHEST) =>
        {
            Some(Data::whole(highest))
        }
        Described::WholeNumber { lowest, highest, .. } => {
            let value = lowest.unwrap_or(1).max(highest.map_or(1, |most| most.min(1)));
            Some(Data::whole(value))
        }
        Described::Choice { choices, .. } => choices.iter().find_map(|choice| match choice {
            Plain::Text(text) => Some(Data::text(text)),
            Plain::Whole(whole) => Some(Data::whole(*whole)),
            _ => None,
        }),
        _ => None,
    }
}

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
fn set_with(place: SettingLevel, name: &'static str, value: &Data) -> Data {
    set_with_all(place, &[(name, value.clone())])
}

/// The small set as its file lays it out, with settings written at a place.
fn set_with_all(place: SettingLevel, settings: &[(&'static str, Data)]) -> Data {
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
    Data::map_of(set)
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

/// The set's one song: its track, and its scene playing the track's clip.
fn the_song(written: &PlacedSettings<'_>) -> Data {
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(spec::SONG)),
        (file_format::SongWords::SCALE, Data::text(SCALE)),
        (file_format::SetSectionWords::TRACKS, Data::List(vec![the_track(written)])),
        (file_format::SetSectionWords::SCENES, Data::List(vec![the_scene(written)])),
    ];
    written.in_part(pairs, SettingLevel::Song)
}

/// The song's one track and its instrument.
fn the_track(written: &PlacedSettings<'_>) -> Data {
    let instrument = written.in_part(Vec::new(), SettingLevel::Instrument);
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::LEAD)),
        (file_format::TrackWords::INSTRUMENT, instrument),
    ];
    written.in_part(pairs, SettingLevel::Track)
}

/// The song's one scene, holding the track's clip.
fn the_scene(written: &PlacedSettings<'_>) -> Data {
    let pairs = vec![
        (file_format::FileLayout::NAME, Data::text(test_names::ONE)),
        (file_format::FileLayout::CLIPS, Data::List(vec![the_clip(written)])),
    ];
    written.in_part(pairs, SettingLevel::Scene)
}

/// The scene's clip, playing the pattern on the track, and running the generator where the setting is a generator's.
fn the_clip(written: &PlacedSettings<'_>) -> Data {
    let mut pairs = vec![
        (file_format::FileLayout::TRACK, Data::text(test_names::LEAD)),
        (file_format::ClipSlotWords::PATTERN, Data::text(test_names::TUNE)),
    ];
    if let SettingLevel::Generator(_) = written.place {
        let named =
            Data::map_of(vec![(file_format::FileLayout::NAME, Data::text(test_names::TRIED))]);
        pairs.push((file_format::FileLayout::GENERATORS, Data::List(vec![named])));
    }
    written.in_part(pairs, SettingLevel::Clip)
}

/// The tables of every generator a table still describes, by where their settings are written.
fn tables() -> Vec<(SettingLevel, &'static [Setting])> {
    let mut tables = Vec::new();
    for entry in GENERATOR_REGISTRY {
        if let Some(table) =
            llamatron_model::objects::generators::generator_setting_table(entry.name)
        {
            tables.push((SettingLevel::Generator(entry.name), table));
        }
    }
    tables
}

/// A value a described object's row offers, as the test writes it: a number at its lowest (held to 1 where that fits),
/// its first choice, on, or a quarter for a setting of text that takes it on an object with nothing set, such as a
/// length; None for any other text.
fn row_sample<O: Clone + 'static, C>(row: &SettingRow<O, C>, blank: &O) -> Option<Data> {
    match &row.allowed {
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
            row.value.store(new, &quarter).is_ok().then(|| Data::text(A_QUARTER))
        }
        _ => None,
    }
}

/// Each of an object's rows the test writes alone, at its place, with the value it is written at, a value of text tried
/// on the object with nothing set.
fn samples_of<O: Clone + 'static, C>(
    place: SettingLevel,
    rows: &[SettingRow<O, C>],
    blank: &O,
) -> Vec<(SettingLevel, &'static str, Data)> {
    rows.iter().filter_map(|row| Some((place, row.setting?, row_sample(row, blank)?))).collect()
}

/// Each of a described object's rows the test writes alone, at its place, with the value it is written at.
fn rows_samples<O: HasLayout<C>, C>(
    place: SettingLevel,
    rows: &[SettingRow<O, C>],
) -> Vec<(SettingLevel, &'static str, Data)> {
    samples_of(place, rows, &O::of(Settings::default()))
}

/// Each declared setting of every generator whose kind's settings are declared, with the value it is written at.
fn generator_samples() -> Vec<(SettingLevel, &'static str, Data)> {
    let mut samples = Vec::new();
    for entry in GENERATOR_REGISTRY {
        let Some(blank) = GeneratorSettings::of_kind(entry.name) else { continue };
        if let Some(layout) = blank.layout() {
            samples.extend(samples_of(SettingLevel::Generator(entry.name), &layout.rows(), &blank));
        }
    }
    samples
}

/// Every setting the test writes alone, by where it is written: each table's, and each of the song's, the track's, the
/// scene's, the clip's, the pattern's, the instrument's and the declared generators' settings, with the value it is
/// written at.
fn samples() -> Vec<(SettingLevel, &'static str, Data)> {
    let mut samples = Vec::new();
    for (place, table) in tables() {
        samples.extend(
            table.iter().filter_map(|setting| Some((place, setting.name, sample(setting)?))),
        );
    }
    samples.extend(rows_samples(SettingLevel::Song, &Song::rows()));
    samples.extend(rows_samples(SettingLevel::Track, &Track::rows()));
    samples.extend(rows_samples(SettingLevel::Scene, &Scene::rows()));
    samples.extend(rows_samples(SettingLevel::Clip, &ClipSlot::rows()));
    samples.extend(rows_samples(SettingLevel::Pattern, &Pattern::layout().rows()));
    samples.extend(rows_samples(SettingLevel::Instrument, &Instrument::layout().rows()));
    samples.extend(generator_samples());
    samples
}

/// Why a setting written alone does not play: the set does not read, or its song does not render; None where it plays.
fn unplayed(place: SettingLevel, name: &'static str, value: &Data) -> Option<String> {
    let setlist = match Setlist::read_data(set_with(place, name, value)) {
        Ok(setlist) => setlist,
        Err(problem) => {
            return Some(format!("{place:?} {name}: the set does not read: {}", problem.message))
        }
    };
    let song = setlist.song(spec::SONG)?;
    let rendered = SongRealizer::new(&setlist, song, Some(SEED)).render();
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
    for style in AccompanimentStyle::ALL {
        let settings = [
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
        if let Err(problem) = SongRealizer::new(&setlist, song, Some(SEED)).render() {
            refused.push(format!("{style:?}: {problem:?}"));
        }
    }
    assert!(refused.is_empty(), "styles that do not play:\n{}", refused.join("\n"));
}

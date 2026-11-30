// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set the tracker opens on when no file is named, built as data: a C major scale, a pattern of four beats, and one
//! song, untitled, of a main track, main1, playing the pattern in its one scene, and a drum track, drum1, with no clips,
//! each with an instrument of its own named after it.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::defaults::DEFAULT_OCTAVE;
use llamatron_model::schema::tables::defaults::DEFAULT_STEP_SIZE;
use llamatron_model::schema::tables::defaults::DEFAULT_TEMPO;
use llamatron_model::schema::tables::file_format::{
    ClipSlotSetting, FileLayout, PatternSetting, Row, ScaleSetting, Section, SetlistSetting,
    SongSetting, TrackSetting,
};
use llamatron_names::{file_format, fill};
use llamatron_strings::{named, names};

const DEFAULT_DRUM_OCTAVE: i128 =
    llamatron_model::schema::tables::defaults::DEFAULT_DRUM_OCTAVE as i128;
/// The scale: C major.
const ROOT: &str = "C";
const STEPS: usize = 16;
const STEPS_A_BEAT: usize = 4;
const ROOT_DEGREE: i128 = 1;
/// The number the first of each kind of thing is named with.
const FIRST: i64 = 1;

/// The first of a kind's names, such as `scene-1` or `main1`, in the way of joining its template gives.
fn first_named(template: &str, word: &str) -> String {
    named(
        template,
        &[(fill::BASE, word.into()), (fill::NUMBER, FIRST.into())],
    )
}

/// The names a new set's song is made of: its main and drum tracks, named for their instruments, its scene, the
/// pattern the main track plays, and the scale.
struct NewSongNames<'a> {
    main: &'a str,
    drum: &'a str,
    scene: &'a str,
    pattern: &'a str,
    scale: &'a str,
}

/// The new song: its tempo and scale, a main track and a drum track each playing its instrument, and one scene whose
/// main track plays the new pattern.
fn new_song(names_of: &NewSongNames<'_>) -> Data {
    let NewSongNames {
        main,
        drum,
        scene,
        pattern,
        scale,
    } = *names_of;
    Data::map_of(vec![
        (FileLayout::NAME, Data::text(names::MSG_DEFAULT_SONG_NAME)),
        (SongSetting::TEMPO, Data::Whole(i128::from(DEFAULT_TEMPO))),
        (SongSetting::SCALE, Data::text(scale)),
        (
            Section::TRACKS,
            Data::List(vec![
                Data::map_of(vec![
                    (FileLayout::NAME, Data::text(main)),
                    (TrackSetting::INSTRUMENT, Data::text(main)),
                ]),
                Data::map_of(vec![
                    (FileLayout::NAME, Data::text(drum)),
                    (TrackSetting::DRUM, Data::Bool(true)),
                    (TrackSetting::INSTRUMENT, Data::text(drum)),
                ]),
            ]),
        ),
        (
            Section::SCENES,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::NAME, Data::text(scene)),
                (
                    FileLayout::CLIPS,
                    Data::List(vec![Data::map_of(vec![
                        (FileLayout::TRACK, Data::text(main)),
                        (ClipSlotSetting::PATTERN, Data::text(pattern)),
                    ])]),
                ),
            ])]),
        ),
    ])
}

/// The new set, its main and drum tracks playing the instruments given.
pub fn new_set(main_instrument: Data, drum_instrument: Data) -> Result<Setlist, String> {
    let scale = first_named(names::MSG_NUMBERED_NAME, names::MSG_NEW_SCALE_WORD);
    let pattern = first_named(names::MSG_NUMBERED_NAME, names::MSG_NEW_PATTERN_WORD);
    let scene = first_named(names::MSG_NUMBERED_NAME, names::MSG_NEW_SCENE_WORD);
    let main = first_named(
        names::MSG_JOINED_NUMBERED_NAME,
        names::MSG_NEW_MAIN_TRACK_WORD,
    );
    let drum = first_named(
        names::MSG_JOINED_NUMBERED_NAME,
        names::MSG_NEW_DRUM_TRACK_WORD,
    );
    let degrees = (0..STEPS)
        .map(|step| {
            if step % STEPS_A_BEAT == 0 {
                Data::Whole(ROOT_DEGREE)
            } else {
                Data::Null
            }
        })
        .collect();
    let with_name = |name: &str, mut settings: Data| {
        if let Data::Map(pairs) = &mut settings {
            pairs.insert(0, (Data::text(FileLayout::NAME), Data::text(name)));
        }
        settings
    };
    let song = new_song(&NewSongNames {
        main: &main,
        drum: &drum,
        scene: &scene,
        pattern: &pattern,
        scale: &scale,
    });
    let set = Data::map_of(vec![
        (SetlistSetting::STEP_SIZE, Data::text(DEFAULT_STEP_SIZE)),
        (
            SetlistSetting::DEFAULT_OCTAVE,
            Data::Whole(i128::from(DEFAULT_OCTAVE)),
        ),
        (
            SetlistSetting::DEFAULT_DRUM_OCTAVE,
            Data::Whole(DEFAULT_DRUM_OCTAVE),
        ),
        (
            SetlistSetting::OCTAVE_LABELS,
            Data::text(file_format::OctaveLabels::LIVE),
        ),
        (
            Section::SCALES,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::NAME, Data::text(&scale)),
                (ScaleSetting::ROOT, Data::text(ROOT)),
                (ScaleSetting::TYPE, Data::text(file_format::Quality::MAJOR)),
            ])]),
        ),
        (
            Section::PATTERNS,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::NAME, Data::text(&pattern)),
                (PatternSetting::STEPS, Data::Whole(STEPS as i128)),
                (PatternSetting::GROUP, Data::text(&main)),
                (Row::DEGREE, Data::List(degrees)),
            ])]),
        ),
        (
            Section::INSTRUMENTS,
            Data::List(vec![
                with_name(&main, main_instrument),
                with_name(&drum, drum_instrument),
            ]),
        ),
        (Section::SONGS, Data::List(vec![song])),
    ]);
    Setlist::read_data(set).map_err(|error| error.message)
}

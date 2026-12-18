// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds a new set.

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::text::fill;
use llamatron_strings::{named, names};

use crate::file::constants::file_format;
use crate::file::constants::file_format::{
    ClipSlotWords, FileLayout, PatternRowWords, PatternWords, ScaleWords, SetSectionWords,
    SetlistWords, SongWords, TrackWords,
};
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::instrument::Instrument;
use crate::objects::setlist::{Setlist, DEFAULT_STEP_SIZE};
use crate::objects::song::settings::DEFAULT_TEMPO;
use crate::objects::track_type::TrackType;
use crate::values::note::{self, DEFAULT_OCTAVE};

const DEFAULT_DRUM_OCTAVE: i128 = note::DEFAULT_DRUM_OCTAVE as i128;
const ROOT: &str = "C";
const STEPS: usize = 16;
const STEPS_PER_BEAT: usize = 4;
const ROOT_DEGREE: i128 = 1;
pub(crate) const FIRST_NUMBER: i64 = 1;
const MAIN_TRACK: TrackId = TrackId::new(1);
const DRUM_TRACK: TrackId = TrackId::new(2);
const FIRST_SCENE: SceneId = SceneId::new(1);

/// A name made of a word and the first number by a template, such as main-1.
pub(crate) fn first_name(template: &str, word: &str) -> String {
    named(template, &[(fill::BASE, word.into()), (fill::NUMBER, FIRST_NUMBER.into())])
}

struct NewSongNames<'a> {
    song: &'a str,
    main: &'a str,
    drum: &'a str,
    scene: &'a str,
    pattern: &'a str,
    scale: &'a str,
}

fn new_song(song_names: &NewSongNames<'_>) -> Data {
    let NewSongNames { song, main, drum, scene, pattern, scale } = *song_names;
    Data::map_of(vec![
        (FileLayout::NAME, Data::text(song)),
        (SongWords::TEMPO, Data::Whole(i128::from(DEFAULT_TEMPO))),
        (SongWords::SCALE, Data::text(scale)),
        (
            SetSectionWords::TRACKS,
            Data::List(vec![
                Data::map_of(vec![
                    (FileLayout::ID, MAIN_TRACK.to_data()),
                    (FileLayout::NAME, Data::text(main)),
                    (TrackWords::INSTRUMENT, Instrument::starting(TrackType::Normal).to_data()),
                ]),
                Data::map_of(vec![
                    (FileLayout::ID, DRUM_TRACK.to_data()),
                    (FileLayout::NAME, Data::text(drum)),
                    (TrackWords::TRACK_TYPE, Data::text(TrackType::Kit.word())),
                    (TrackWords::INSTRUMENT, Instrument::starting(TrackType::Kit).to_data()),
                ]),
            ]),
        ),
        (
            SetSectionWords::SCENES,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::ID, FIRST_SCENE.to_data()),
                (FileLayout::NAME, Data::text(scene)),
            ])]),
        ),
        (
            FileLayout::CLIPS,
            Data::List(vec![Data::List(vec![
                FIRST_SCENE.to_data(),
                MAIN_TRACK.to_data(),
                Data::map_of(vec![(
                    ClipSlotWords::PATTERNS,
                    Data::List(vec![Data::text(pattern)]),
                )]),
            ])]),
        ),
    ])
}

pub fn new_set() -> Result<Setlist, String> {
    let song = first_name(names::MSG_NUMBERED_NAME, names::MSG_NEW_SONG_WORD);
    let scale = first_name(names::MSG_NUMBERED_NAME, names::MSG_NEW_SCALE_WORD);
    let pattern = first_name(names::MSG_NUMBERED_NAME, names::MSG_NEW_PATTERN_WORD);
    let scene = first_name(names::MSG_NUMBERED_NAME, names::MSG_NEW_SCENE_WORD);
    let main = first_name(names::MSG_JOINED_NUMBERED_NAME, names::MSG_NEW_MAIN_TRACK_WORD);
    let drum = first_name(names::MSG_JOINED_NUMBERED_NAME, names::MSG_NEW_DRUM_TRACK_WORD);
    let degrees = (0..STEPS)
        .map(|step| if step % STEPS_PER_BEAT == 0 { Data::Whole(ROOT_DEGREE) } else { Data::Null })
        .collect();
    let song_names = NewSongNames {
        song: &song,
        main: &main,
        drum: &drum,
        scene: &scene,
        pattern: &pattern,
        scale: &scale,
    };
    let song = new_song(&song_names);
    let set = Data::map_of(vec![
        (SetlistWords::STEP_SIZE, Data::text(DEFAULT_STEP_SIZE)),
        (SetlistWords::DEFAULT_OCTAVE, Data::Whole(i128::from(DEFAULT_OCTAVE))),
        (SetlistWords::DEFAULT_DRUM_OCTAVE, Data::Whole(DEFAULT_DRUM_OCTAVE)),
        (SetlistWords::OCTAVE_LABELS, Data::text(file_format::OctaveLabelsWords::LIVE)),
        (
            SetSectionWords::SCALES,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::NAME, Data::text(&scale)),
                (ScaleWords::ROOT, Data::text(ROOT)),
                (ScaleWords::TYPE, Data::text(file_format::ChordQualityWords::MAJOR)),
            ])]),
        ),
        (
            SetSectionWords::PATTERNS,
            Data::List(vec![Data::map_of(vec![
                (FileLayout::NAME, Data::text(&pattern)),
                (PatternWords::STEPS, Data::Whole(STEPS as i128)),
                (PatternRowWords::DEGREE, Data::List(degrees)),
            ])]),
        ),
        (SetSectionWords::SONGS, Data::List(vec![song])),
    ]);
    Setlist::read_data(set).map_err(|error| error.message)
}

#[cfg(test)]
mod tests {
    use super::new_set;

    /// A new set's song starts with a melodic track and a drum track beside it, so that both kinds show.
    #[test]
    fn a_new_set_starts_with_a_melodic_track_and_a_drum_track() {
        let set = new_set().expect("a new set reads");
        let name = set.song_names()[0].to_string();
        let song = set.song(&name).expect("its song");
        let drums: Vec<bool> = song.tracks().iter().map(|track| track.is_drum()).collect();
        assert_eq!(drums, [false, true]);
    }

    /// A new set's song is named as a song added to a set is, its word and the first number.
    #[test]
    fn a_new_sets_song_is_named_song_1() {
        let set = new_set().expect("a new set reads");
        assert_eq!(set.song_names(), ["song-1"]);
    }

    /// A new set's first pattern is in no group, organizing left to the person (the user, 2026-12-18).
    #[test]
    fn a_new_sets_first_pattern_is_in_no_group() {
        let set = new_set().expect("a new set reads");
        assert!(set.pattern_groups().is_empty(), "a new set has no group");
        assert_eq!(set.patterns_in(None).len(), 1, "its one pattern is in no group");
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scenario's pattern built step by step, and its song as the tests hear it: played into clips with the tests' seed,
//! the clip a track plays in its first scene, the chords a clip sounds, and a player of the song.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::clip::FinishedClip;
use llamatron_engine::generators::parts::parts_of;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::{Pattern, WORDS};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::player::Player;
use llamatron_playback::realtime::score::PlayableSong;
use llamatron_playback::realtime::transport::routes;

use crate::{read_set, track_id};

/// What a clip sounds: each note or chord's start, and its MIDI numbers, lowest first.
pub type HeardChord = (Rational, Vec<i64>);

/// The length of each step of a scenario's pattern, a quarter note.
pub const STEP_SIZE: (i128, i128) = (1, 4);

/// A pattern whose steps each play their degree, or nothing, and which says some Words.
pub fn pattern_of(degrees: &[Option<i64>], words: &[&str]) -> Pattern {
    let step_size = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let mut pattern = Pattern::blank(degrees.len() as i64, None, TrackType::Normal, step_size)
        .expect("a pattern");
    for (step, degree) in degrees.iter().enumerate() {
        if let Some(degree) = degree {
            pattern
                .set_value(PatternRowWords::DEGREE, step, Some(Data::whole(*degree)))
                .expect("the degree");
        }
    }
    let lines: Vec<String> = words.iter().map(|line| line.to_string()).collect();
    pattern.set(&WORDS, Some(lines)).expect("the words");
    pattern
}

/// The scenario's song played into clips with the tests' seed.
pub fn rendered(set: &Setlist) -> ExportedSong {
    let song = set.song(spec::SONG).expect("the scenario's song");
    SongRealizer::new(set, song, Some(TEST_SEED)).render().expect("the scenario renders")
}

/// The clip a track plays in the first scene of the scenario's song, played with the tests' seed.
pub fn first_clip(set: &Setlist, track: &str) -> FinishedClip {
    let song = set.song(spec::SONG).expect("the scenario's song");
    let grid = rendered(set);
    grid.rows[0].clip_of(track_id(song, track)).expect("the track's clip").clone()
}

/// The chords a clip sounds: each note part's start and its pitches, lowest first.
pub fn heard_chords(clip: &FinishedClip) -> Vec<HeardChord> {
    let sounds = clip.resolved_sounds().expect("the clip's sounds");
    let mut heard = Vec::new();
    for part in parts_of(&sounds).iter().filter(|part| part.is_note()) {
        let mut pitches: Vec<i64> = part.notes().iter().map(|note| note.midi).collect();
        pitches.sort();
        heard.push((part.start, pitches));
    }
    heard
}

/// A player of a scenario's song, read from its file, sending straight away.
pub fn scenario_player(file: &str) -> Player {
    let document = Document::new(read_set(file), None);
    let score =
        PlayableSong::new(document.setlist(), document.song(), &routes(&document), Some(TEST_SEED));
    let no_lead = 0.0;
    Player::new(score.expect("the song renders"), no_lead)
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician on a track's Musician tab plays after the Accompaniment built into a clip: playing a guitar's ringing
//! strums busier strikes them more often within their places, and the clip lasts as long as it is written.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_math::Rational;
use llamatron_model::objects::choices::musician::{Activity, BandPlayer};
use llamatron_model::objects::generators::constants::generators::{ACCOMPANIMENT, MUSICIAN};
use llamatron_model::objects::generators::musician::{ACTIVITY, PLAYER};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_playback::constants::spec;
use llamatron_tests::accompaniments::{played_by_musician_c_then_f, PLAYER_TRACK};
use llamatron_tests::track_id;
/// The octave the clip's chords are written in.
const MIDDLE_OCTAVE: i64 = 4;
/// The bars the clip writes.
const WRITTEN_BARS: i128 = 2;

/// A player's Musician playing very busily.
fn very_busy(instrument: BandPlayer) -> GeneratorSettings {
    let mut musician = GeneratorSettings::of_kind(MUSICIAN).expect("a Musician");
    musician.set(&PLAYER, Some(instrument)).expect("a player");
    musician.set(&ACTIVITY, Some(Activity::VeryBusy)).expect("an activity");
    musician
}

/// How long the player's clip lasts when its chords play through an Accompaniment, then a Musician.
fn clip_length(accompaniment: &GeneratorSettings, musician: &GeneratorSettings) -> Rational {
    let set = played_by_musician_c_then_f(accompaniment, musician, MIDDLE_OCTAVE);
    let song = set.song(spec::SONG).expect("the scenario's song");
    let grid =
        SongRealizer::new(&set, song, Some(TEST_SEED)).render().expect("the scenario renders");
    let clip = grid.rows[0].clip_of(track_id(song, PLAYER_TRACK)).expect("the player's clip");
    clip.total_length().expect("the clip's length")
}

#[test]
fn a_very_busy_guitarist_over_ringing_strums_keeps_the_clips_length() {
    let accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    let length = clip_length(&accompaniment, &very_busy(BandPlayer::RhythmGuitarist));
    assert_eq!(length, Rational::whole(WRITTEN_BARS));
}

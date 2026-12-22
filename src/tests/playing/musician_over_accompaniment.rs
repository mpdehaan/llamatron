// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician on a track's Musician tab plays after the Accompaniment built into a clip: playing a guitar's ringing
//! strums busier strikes them more often within their places, and the clip lasts as long as it is written.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::clip::FinishedClip;
use llamatron_math::Rational;
use llamatron_model::objects::choices::musician::{Activity, BandPlayer};
use llamatron_model::objects::generators::constants::generators::{ACCOMPANIMENT, MUSICIAN};
use llamatron_model::objects::generators::musician::{ACTIVITY, PLAYER};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_tests::accompaniments::{played_by_musician_c_then_f, PLAYER_TRACK};
use llamatron_tests::scenarios::{first_clip, heard_chords};

/// The octave the clip's chords are written in.
const MIDDLE_OCTAVE: i64 = 4;
/// The bars the clip writes.
const WRITTEN_BARS: i128 = 2;

/// A rhythm guitarist's Musician playing as busily as an activity says.
fn guitarist(activity: Activity) -> GeneratorSettings {
    let mut musician = GeneratorSettings::of_kind(MUSICIAN).expect("a Musician");
    musician.set(&PLAYER, Some(BandPlayer::RhythmGuitarist)).expect("a player");
    musician.set(&ACTIVITY, Some(activity)).expect("an activity");
    musician
}

/// The clip whose chords play through an Accompaniment's ringing strums, then a rhythm guitarist.
fn strummed(activity: Activity) -> FinishedClip {
    let accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    let set = played_by_musician_c_then_f(&accompaniment, &guitarist(activity), MIDDLE_OCTAVE);
    first_clip(&set, PLAYER_TRACK)
}

#[test]
fn a_busier_guitarist_strikes_ringing_strums_more_often_and_keeps_the_clips_length() {
    let written = strummed(Activity::AsWritten);
    let busier = strummed(Activity::VeryBusy);
    let (few, more) = (heard_chords(&written).len(), heard_chords(&busier).len());
    assert!(more > few, "{more} strikes very busy, {few} as written");
    let length = busier.total_length().expect("the clip's length");
    assert_eq!(length, Rational::whole(WRITTEN_BARS));
}

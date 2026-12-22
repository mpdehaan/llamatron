// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The grid a made song's band and drums play on (WIZ-26.19): jump blues's patterns step in eighth triplets, the "and"
//! of each beat its third triplet so that the pair swings long and short, and funk's step in sixteenths; the guide
//! tracks keep their own steps. Funk swings its sixteenths through the factory's swing 54 and the second line its
//! eighths through 8th swing 58; early rock and roll swings its eighths at 56 through a groove of the set made for it,
//! its second cell moved 12% of an eighth; arena rock plays straight.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::Rational;
use llamatron_model::objects::clip::PATTERNS;
use llamatron_model::objects::groove::CELLS;
use llamatron_model::objects::pattern::{Pattern, STEP_SIZE};
use llamatron_model::objects::song;
use llamatron_model::objects::song::constants::genres::{
    ARENA_ROCK, BLUES, FUNK, FUNK_GENRE, JUMP_BLUES, NEW_ORLEANS, ROCK, ROCK_AND_ROLL,
};
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_RIDE_TRACK, MSG_WIZARD_TUNE_TRACK,
};

use super::made_song::MadeSong;

const SEED: i64 = 3;
/// The steps a bar holds on triplets and on sixteenths, and the triplets of a beat.
const TRIPLETS_IN_A_BAR: i128 = 12;
const SIXTEENTHS_IN_A_BAR: i128 = 16;
const TRIPLETS_IN_A_BEAT: usize = 3;
/// The middle triplet of a beat, counted from 0, which a pair of swung eighths never strikes.
const MIDDLE_TRIPLET: usize = 1;
/// The swings: funk's and the second line's factory grooves, and rock and roll's cells, the second 12% of an eighth late.
const FUNK_SWING: &str = "swing 54";
const SECOND_LINE_SWING: &str = "8th swing 58";
const ROCK_AND_ROLL_CELLS: [i64; 2] = [0, 12];

/// A made song of a style, at the tests' seed.
fn made(subgenre: &'static Subgenre) -> MadeSong {
    MadeSong::of(subgenre, SEED)
}

/// Every pattern a track of a made song plays, with its track.
fn patterns_by_track(made: &MadeSong) -> Vec<(String, Pattern)> {
    let mut found = Vec::new();
    for scene in made.song().scenes() {
        for (track, clip) in scene.clip_slots() {
            let patterns = clip.get(&PATTERNS);
            let played = patterns.iter().filter_map(|name| made.set().pattern(name));
            let name = made.song().track_name(*track);
            found.extend(played.map(|pattern| (name.clone(), pattern.clone())));
        }
    }
    found
}

/// Holds that every band and drum pattern of a made song steps on one length.
fn assert_band_steps(subgenre: &'static Subgenre, steps_in_a_bar: i128) {
    let guides = [MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_TUNE_TRACK];
    let band = patterns_by_track(&made(subgenre));
    let played = band.iter().filter(|(track, _)| !guides.contains(&track.as_str()));
    for (track, pattern) in played {
        let step = Rational::new(1, steps_in_a_bar);
        assert_eq!(pattern.own(&STEP_SIZE), Some(step), "{}: {track}", subgenre.name);
    }
}

#[test]
fn jump_blues_plays_on_triplets_and_funk_on_sixteenths() {
    let jump_blues = presets_of(BLUES, JUMP_BLUES).expect("the wizard writes jump blues");
    assert_band_steps(jump_blues, TRIPLETS_IN_A_BAR);
    let funk = presets_of(FUNK_GENRE, FUNK).expect("the wizard writes funk");
    assert_band_steps(funk, SIXTEENTHS_IN_A_BAR);
}

#[test]
fn jump_blues_ride_strikes_each_beat_long_and_short() {
    let jump_blues = presets_of(BLUES, JUMP_BLUES).expect("the wizard writes jump blues");
    let ride = patterns_by_track(&made(jump_blues))
        .into_iter()
        .filter(|(track, _)| track == MSG_WIZARD_RIDE_TRACK)
        .map(|(_, pattern)| pattern)
        .next()
        .expect("the ride of jump blues plays");
    let first_bar = TRIPLETS_IN_A_BAR as usize;
    let struck: Vec<usize> = (0..first_bar).filter(|step| ride.has_sound(*step)).collect();
    assert!(!struck.is_empty());
    assert!(struck.iter().all(|step| step % TRIPLETS_IN_A_BEAT != MIDDLE_TRIPLET), "{struck:?}");
}

/// The groove a made song names, where it names one.
fn song_groove(made: &MadeSong) -> Option<String> {
    made.song().own(&song::GROOVE)
}

#[test]
fn funk_the_second_line_and_rock_and_roll_swing_and_arena_rock_plays_straight() {
    let funk = made(presets_of(FUNK_GENRE, FUNK).expect("the wizard writes funk"));
    assert_eq!(song_groove(&funk).as_deref(), Some(FUNK_SWING));
    let second_line =
        made(presets_of(FUNK_GENRE, NEW_ORLEANS).expect("the wizard writes New Orleans"));
    assert_eq!(song_groove(&second_line).as_deref(), Some(SECOND_LINE_SWING));
    let rock_and_roll =
        made(presets_of(ROCK, ROCK_AND_ROLL).expect("the wizard writes rock and roll"));
    let name = song_groove(&rock_and_roll).expect("rock and roll swings");
    let groove = rock_and_roll.set().groove(&name).expect("the set holds the swing");
    assert_eq!(groove.get(&CELLS), ROCK_AND_ROLL_CELLS.to_vec());
    let arena_rock = made(presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock"));
    assert_eq!(song_groove(&arena_rock), None);
}

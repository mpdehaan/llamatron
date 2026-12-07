// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The grid a made song's band and drums play on (WIZ-26.19): a shuffle's patterns step in eighth triplets, the "and"
//! of each beat its third triplet so that the pair swings long and short, and funk's step in sixteenths; the guide
//! tracks keep their own steps.

use llamatron_math::Rational;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::genre_names::{BLUES, FUNK, FUNK_GENRE, SHUFFLE};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_TUNE_TRACK,
};
use llamatron_wizard::chart::Choices;
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::Subgenre;

const SONG: &str = "made by the wizard";
const SEED: i64 = 3;
/// The steps a bar holds on triplets and on sixteenths, and the triplets of a beat.
const TRIPLETS_IN_A_BAR: i128 = 12;
const SIXTEENTHS_IN_A_BAR: i128 = 16;
const TRIPLETS_IN_A_BEAT: usize = 3;
/// The middle triplet of a beat, counted from 0, which a pair of shuffled eighths never strikes.
const MIDDLE_TRIPLET: usize = 1;

/// A made song's set.
fn made_set(subgenre: &'static Subgenre) -> Setlist {
    let empty = Setlist::empty().expect("an empty set");
    make_song(&empty, &Choices::new(subgenre, SEED), SONG).expect("the made song")
}

/// Every pattern a track of the song plays, with its track.
fn patterns_by_track(set: &Setlist) -> Vec<(String, Pattern)> {
    let song = set.song(SONG).expect("the song");
    let mut found = Vec::new();
    for scene in song.scenes() {
        for (track, clip) in scene.clip_slots() {
            let patterns = clip.pattern_names();
            let held = patterns.iter().filter_map(|name| set.pattern(name));
            found.extend(held.map(|pattern| (track.clone(), pattern.clone())));
        }
    }
    found
}

/// Holds that every band and drum pattern of a made song steps on one length.
fn assert_band_steps(subgenre: &'static Subgenre, steps_in_a_bar: i128) {
    let guides = [MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_TUNE_TRACK];
    let set = made_set(subgenre);
    let band = patterns_by_track(&set);
    let played = band
        .iter()
        .filter(|(track, _)| !guides.contains(&track.as_str()));
    for (track, pattern) in played {
        let step = Rational::new(1, steps_in_a_bar);
        assert_eq!(
            pattern.step_size(),
            Some(step),
            "{}: {track}",
            subgenre.name
        );
    }
}

#[test]
fn a_shuffle_plays_on_triplets_and_funk_on_sixteenths() {
    let shuffle = presets_of(BLUES, SHUFFLE).expect("the wizard writes the shuffle");
    assert_band_steps(shuffle, TRIPLETS_IN_A_BAR);
    let funk = presets_of(FUNK_GENRE, FUNK).expect("the wizard writes funk");
    assert_band_steps(funk, SIXTEENTHS_IN_A_BAR);
}

#[test]
fn a_shuffles_hats_strike_each_beat_long_and_short() {
    let shuffle = presets_of(BLUES, SHUFFLE).expect("the wizard writes the shuffle");
    let set = made_set(shuffle);
    let hats = patterns_by_track(&set)
        .into_iter()
        .filter(|(track, _)| track == MSG_WIZARD_HATS_TRACK)
        .map(|(_, pattern)| pattern)
        .next()
        .expect("the shuffle's hats play");
    let first_bar = TRIPLETS_IN_A_BAR as usize;
    let struck: Vec<usize> = (0..first_bar)
        .filter(|step| hats.has_sound(*step))
        .collect();
    assert!(!struck.is_empty());
    assert!(
        struck
            .iter()
            .all(|step| step % TRIPLETS_IN_A_BEAT != MIDDLE_TRIPLET),
        "{struck:?}"
    );
}

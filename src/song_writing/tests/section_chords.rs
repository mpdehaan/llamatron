// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's chords follow its job in a song with a chorus: a verse loop that stays on the home chord without the
//! dominant fits better than one that moves to it, a pre-chorus loop away from home better than one that touches it,
//! and a chorus loop that starts at home better than one that does not; and in arena rock songs with a chorus, more
//! choruses start on the home chord than the subgenre's own weights alone would give.

use llamatron_model::schema::tables::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_music_theory::numeral::{Numeral, FLAT_VII, I, IV, V, VI};
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::harmony::{chorus_fit, pre_chorus_fit, verse_fit};

const SEEDS: std::ops::Range<i64> = 1..61;
const STAYING: [Numeral; 4] = [I, FLAT_VII, IV, I];
const MOVING: [Numeral; 4] = [I, V, VI, IV];
const AWAY: [Numeral; 4] = [IV, V, IV, V];
const TOUCHING_HOME: [Numeral; 4] = [IV, I, IV, V];
const FROM_HOME: [Numeral; 4] = [I, V, VI, IV];
const FROM_FOUR: [Numeral; 4] = [IV, I, V, VI];
/// The share of arena rock's chorus loops, by weight, that start on the home chord, in its likelier major key.
const ARENA_ROCK_HOME_SHARE: f64 = 0.8;

#[test]
fn each_sections_loop_fits_its_job() {
    assert!(verse_fit(&STAYING.as_slice()) > verse_fit(&MOVING.as_slice()));
    assert!(pre_chorus_fit(&AWAY.as_slice()) > pre_chorus_fit(&TOUCHING_HOME.as_slice()));
    assert!(chorus_fit(&FROM_HOME.as_slice()) > chorus_fit(&FROM_FOUR.as_slice()));
}

#[test]
fn more_arena_rock_choruses_start_at_home_than_the_weights_alone_give() {
    let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    let mut choruses = 0;
    let mut at_home = 0;
    for seed in SEEDS {
        let chart = Chart::write(&WizardChoices::new(subgenre, seed));
        let Some(chorus) =
            chart.sections.iter().find(|section| section.part == SectionKind::Chorus)
        else {
            continue;
        };
        choruses += 1;
        if chorus.chords.first() == Some(&I) {
            at_home += 1;
        }
    }
    let share = f64::from(at_home) / f64::from(choruses.max(1));
    assert!(share > ARENA_ROCK_HOME_SHARE, "{at_home} of {choruses}");
}

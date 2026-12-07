// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each drummer fills in its style (WIZ-26.28, after the drumming styles): funk barely fills, its toms silent outside
//! the sections whose riding hand plays the floor tom; disco's kick strikes every beat of a section's last bar, fill
//! or none; the sixties' tambourine plays on through a fill; and the rock styles fill in sixteenths.

use llamatron_names::genre_names::{ARENA_ROCK, BRITISH_INVASION, DISCO, FUNK, FUNK_GENRE, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_KICK_TRACK, MSG_WIZARD_TAMBOURINE_TRACK, MSG_WIZARD_TOMS_TRACK,
};
use llamatron_wizard::chart::Part;
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::subgenre::{Subgenre, EIGHTHS_IN_A_BAR};

use crate::song_drums::{beats_of, steps_in_a_bar, struck_in_last_bar, MadeSong};

const SEEDS: std::ops::Range<i64> = 1..9;
/// The eighth of beat four's backbeat, where the sixties' tambourine strikes.
const BEAT_FOUR: usize = 6;
/// The sixteenths of an eighth: a stroke off every other step is a sixteenth's.
const SIXTEENTHS_IN_AN_EIGHTH: usize = 2;

fn subgenre(genre: &str, name: &str) -> &'static Subgenre {
    presets_of(genre, name).expect("the wizard writes the style")
}

/// Whether a part's riding hand plays the floor tom, or the section holds no fill of its own to test.
fn rides_the_floor_tom_or_ends(part: Part) -> bool {
    matches!(
        part,
        Part::PreChorus | Part::Intro | Part::Bridge | Part::Ending
    )
}

#[test]
fn funk_never_fills_down_the_toms() {
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(FUNK_GENRE, FUNK), seed);
        for (place, scene) in song.scenes().iter().enumerate() {
            if rides_the_floor_tom_or_ends(song.chart.sections[place].part) {
                continue;
            }
            let toms = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK);
            assert!(toms.is_none(), "seed {seed}, scene {place}");
        }
    }
}

#[test]
fn discos_kick_strikes_every_beat_through_its_fills() {
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(FUNK_GENRE, DISCO), seed);
        let scenes = song.scenes();
        for (place, section) in song.chart.sections.iter().enumerate() {
            let stops = song
                .chart
                .sections
                .get(place + 1)
                .is_some_and(|next| next.part == Part::Chorus)
                && matches!(section.part, Part::Bridge | Part::Solo);
            if rides_the_floor_tom_or_ends(section.part) || stops {
                continue;
            }
            let kick = song
                .pattern_in(&scenes[place], MSG_WIZARD_KICK_TRACK)
                .expect("disco's kick plays");
            let every_beat = beats_of(steps_in_a_bar(&kick));
            assert_eq!(
                struck_in_last_bar(&kick, section),
                every_beat,
                "seed {seed}, scene {place}"
            );
        }
    }
}

#[test]
fn the_sixties_tambourine_plays_on_through_a_fill() {
    let mut heard = 0;
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(ROCK, BRITISH_INVASION), seed);
        let scenes = song.scenes();
        for (place, section) in song.chart.sections.iter().enumerate() {
            let scene = &scenes[place];
            let fills = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK).is_some();
            let Some(tambourine) = song.pattern_in(scene, MSG_WIZARD_TAMBOURINE_TRACK) else {
                continue;
            };
            if !fills || rides_the_floor_tom_or_ends(section.part) {
                continue;
            }
            let steps = steps_in_a_bar(&tambourine);
            let beat_four = BEAT_FOUR * steps / EIGHTHS_IN_A_BAR;
            let last_bar = struck_in_last_bar(&tambourine, section);
            assert!(
                last_bar.contains(&beat_four),
                "seed {seed}, scene {place}: {last_bar:?}"
            );
            heard += 1;
        }
    }
    assert!(heard > 0, "some fill has the tambourine playing");
}

#[test]
fn the_rock_styles_fill_in_sixteenths() {
    let mut fills = 0;
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(ROCK, ARENA_ROCK), seed);
        for (place, scene) in song.scenes().iter().enumerate() {
            let section = &song.chart.sections[place];
            if rides_the_floor_tom_or_ends(section.part) {
                continue;
            }
            let Some(toms) = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK) else {
                continue;
            };
            let on_a_sixteenth = struck_in_last_bar(&toms, section)
                .iter()
                .any(|step| !step.is_multiple_of(SIXTEENTHS_IN_AN_EIGHTH));
            assert!(on_a_sixteenth, "seed {seed}, scene {place}");
            fills += 1;
        }
    }
    assert!(fills > 0, "some arena rock section fills");
}

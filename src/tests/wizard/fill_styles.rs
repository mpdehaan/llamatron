// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each drummer fills in its style (WIZ-26.28, after the drumming styles): funk barely fills, its toms silent outside
//! the sections whose riding hand plays the floor tom; disco's kick strikes every beat of a section's last bar, fill
//! or none; the sixties' tambourine plays on through a fill; the rock styles fill in sixteenths; and a twelve-bar
//! chorus turns around into the next on its last beat, the snare and then the floor tom on the last triplet; and a
//! ballad leads into some choruses with a beat of silence, the kick and the snare resting on the last beat.

use llamatron_names::genre_names::{
    ARENA_ROCK, BLUES, BRITISH_INVASION, DISCO, FUNK, FUNK_GENRE, ROCK, ROCK_BALLAD, SHUFFLE,
};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_KICK_TRACK, MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TAMBOURINE_TRACK,
    MSG_WIZARD_TOMS_TRACK,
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
/// The beats of a bar.
const BEATS_IN_A_BAR: usize = 4;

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

#[test]
fn a_twelve_bar_chorus_turns_around_into_the_next_on_its_last_beat() {
    let mut turned = 0;
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(BLUES, SHUFFLE), seed);
        let scenes = song.scenes();
        let sections = &song.chart.sections;
        let last_chorus = sections
            .iter()
            .rposition(|section| section.part == Part::Chorus);
        for place in 0..sections.len().saturating_sub(1) {
            let into_another = sections[place].part == Part::Chorus
                && sections[place + 1].part == Part::Chorus
                && Some(place + 1) != last_chorus;
            if !into_another {
                continue;
            }
            let toms = song
                .pattern_in(&scenes[place], MSG_WIZARD_TOMS_TRACK)
                .expect("the turnaround's floor tom");
            let steps = steps_in_a_bar(&toms);
            assert_eq!(
                struck_in_last_bar(&toms, &sections[place]),
                vec![steps - 1],
                "seed {seed}, scene {place}"
            );
            let snare = song
                .pattern_in(&scenes[place], MSG_WIZARD_SNARE_TRACK)
                .expect("the snare plays");
            let last_beat = steps - steps / BEATS_IN_A_BAR;
            let struck = struck_in_last_bar(&snare, &sections[place]);
            assert!(
                struck.contains(&last_beat),
                "seed {seed}, scene {place}: {struck:?}"
            );
            turned += 1;
        }
    }
    assert!(turned > 0, "some shuffle chorus turns around into the next");
}

/// Whether a section's last beat is silent on a track whose last bar strikes before it.
fn rests_on_the_last_beat(song: &MadeSong, place: usize, track: &str) -> bool {
    let scenes = song.scenes();
    let Some(pattern) = song.pattern_in(&scenes[place], track) else {
        return false;
    };
    let steps = steps_in_a_bar(&pattern);
    let last_beat = steps - steps / BEATS_IN_A_BAR;
    let struck = struck_in_last_bar(&pattern, &song.chart.sections[place]);
    !struck.is_empty() && struck.iter().all(|step| *step < last_beat)
}

#[test]
fn a_ballad_leads_into_some_choruses_with_a_beat_of_silence() {
    let mut silences = 0;
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(ROCK, ROCK_BALLAD), seed);
        let sections = &song.chart.sections;
        let into_a_chorus = (0..sections.len().saturating_sub(1)).filter(|place| {
            sections[place + 1].part == Part::Chorus && sections[*place].part != Part::Chorus
        });
        silences += into_a_chorus
            .filter(|place| {
                [MSG_WIZARD_KICK_TRACK, MSG_WIZARD_SNARE_TRACK]
                    .iter()
                    .all(|track| rests_on_the_last_beat(&song, *place, track))
            })
            .count();
    }
    assert!(
        silences > 0,
        "some rock ballad leads into a chorus with a beat of silence"
    );
}

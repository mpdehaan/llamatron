// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each drummer fills in its style (WIZ-26.28, after the drumming styles): funk barely fills, its toms silent outside
//! the sections whose riding hand plays the floor tom; disco's kick strikes every beat of a section's last bar, fill
//! or none; the sixties' tambourine plays on through a fill; the rock styles fill in sixteenths; and a twelve-bar
//! chorus turns around into the next on its last beat, the snare and then the floor tom on the last triplet; and a
//! ballad leads into some choruses with a beat of silence, the kick and the snare resting on the last beat.

use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::constants::genres::{
    ARENA_ROCK, BLUES, BRITISH_INVASION, DISCO, FUNK, FUNK_GENRE, JUMP_BLUES, ROCK, ROCK_BALLAD,
};
use llamatron_song_writing::chart::{Section, SectionKind};
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::subgenre::{Subgenre, EIGHTHS_IN_A_BAR};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_KICK_TRACK, MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TAMBOURINE_TRACK,
    MSG_WIZARD_TOMS_TRACK,
};

use super::made_song::MadeSong;
use super::song_drums::{beats_of, steps_in_a_bar, struck_in_last_bar};

const SEEDS: std::ops::Range<i64> = 1..9;
/// The eighth of beat four's backbeat, where the sixties' tambourine strikes.
const BEAT_FOUR: usize = 6;
/// The sixteenths of an eighth: a stroke off every other step is a sixteenth's.
const SIXTEENTHS_IN_AN_EIGHTH: usize = 2;
/// The beats of a bar.
const BEATS_IN_A_BAR: usize = 4;

#[expect(clippy::expect_used, reason = "a helper of the tests: its failure is the test's report")]
fn subgenre(genre: &str, name: &str) -> &'static Subgenre {
    presets_of(genre, name).expect("the wizard writes the style")
}

/// Each section of a song that holds a fill of its own on the toms, with its place and the pattern a track plays in
/// it, where it plays one.
fn filled_sections<'a>(song: &'a MadeSong, track: &str) -> Vec<(usize, &'a Section, Pattern)> {
    let scenes = song.scenes();
    let mut filled = Vec::new();
    for (place, section) in song.chart.sections.iter().enumerate() {
        let toms = song.pattern_in(&scenes[place], MSG_WIZARD_TOMS_TRACK);
        if rides_the_floor_tom_or_ends(section.part) || toms.is_none() {
            continue;
        }
        let played = song.pattern_in(&scenes[place], track);
        filled.extend(played.map(|pattern| (place, section, pattern)));
    }
    filled
}

/// Whether a part's riding hand plays the floor tom, or the section holds no fill of its own to test.
fn rides_the_floor_tom_or_ends(part: SectionKind) -> bool {
    matches!(
        part,
        SectionKind::PreChorus | SectionKind::Intro | SectionKind::Bridge | SectionKind::Ending
    )
}

#[test]
fn funk_never_fills_down_the_toms() {
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(FUNK_GENRE, FUNK), seed);
        let scenes = song.scenes();
        let filling = scenes
            .iter()
            .enumerate()
            .filter(|(place, _)| !rides_the_floor_tom_or_ends(song.chart.sections[*place].part));
        for (place, scene) in filling {
            let toms = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK);
            assert!(toms.is_none(), "seed {seed}, scene {place}");
        }
    }
}

/// Whether a chart's section of a place ends in a fill of its own: its riding hand is not on the floor tom, and it is
/// no bridge or solo that stops before a chorus.
fn fills(sections: &[Section], place: usize) -> bool {
    let section = &sections[place];
    let stops = sections.get(place + 1).is_some_and(|next| next.part == SectionKind::Chorus)
        && matches!(section.part, SectionKind::Bridge | SectionKind::Solo);
    !rides_the_floor_tom_or_ends(section.part) && !stops
}

#[test]
fn discos_kick_strikes_every_beat_through_its_fills() {
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(FUNK_GENRE, DISCO), seed);
        let scenes = song.scenes();
        let sections = &song.chart.sections;
        let filling = sections.iter().enumerate().filter(|(place, _)| fills(sections, *place));
        for (place, section) in filling {
            let kick =
                song.pattern_in(&scenes[place], MSG_WIZARD_KICK_TRACK).expect("disco's kick plays");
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
        for (place, section, tambourine) in filled_sections(&song, MSG_WIZARD_TAMBOURINE_TRACK) {
            let steps = steps_in_a_bar(&tambourine);
            let beat_four = BEAT_FOUR * steps / EIGHTHS_IN_A_BAR;
            let last_bar = struck_in_last_bar(&tambourine, section);
            assert!(last_bar.contains(&beat_four), "seed {seed}, scene {place}: {last_bar:?}");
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
        for (place, section, toms) in filled_sections(&song, MSG_WIZARD_TOMS_TRACK) {
            let on_a_sixteenth = struck_in_last_bar(&toms, section)
                .iter()
                .any(|step| !step.is_multiple_of(SIXTEENTHS_IN_AN_EIGHTH));
            assert!(on_a_sixteenth, "seed {seed}, scene {place}");
            fills += 1;
        }
    }
    assert!(fills > 0, "some arena rock section fills");
}

/// The places of a chart's choruses that run into another chorus, the last chorus's aside.
fn turnarounds(sections: &[Section]) -> Vec<usize> {
    let last_chorus = sections.iter().rposition(|section| section.part == SectionKind::Chorus);
    let runs_into_another = |place: &usize| {
        sections[*place].part == SectionKind::Chorus
            && sections[place + 1].part == SectionKind::Chorus
            && Some(place + 1) != last_chorus
    };
    (0..sections.len().saturating_sub(1)).filter(runs_into_another).collect()
}

/// A chorus of a place turns around into the next on its last beat: the floor tom alone on its last bar's last step,
/// and the snare on its last beat.
#[expect(clippy::expect_used, reason = "a helper of the tests: its failure is the test's report")]
fn assert_turns_around(song: &MadeSong, place: usize, seed: i64) {
    let scene = &song.scenes()[place];
    let section = &song.chart.sections[place];
    let toms = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK).expect("the turnaround's floor tom");
    let steps = steps_in_a_bar(&toms);
    assert_eq!(struck_in_last_bar(&toms, section), vec![steps - 1], "seed {seed}, scene {place}");
    let snare = song.pattern_in(scene, MSG_WIZARD_SNARE_TRACK).expect("the snare plays");
    let last_beat = steps - steps / BEATS_IN_A_BAR;
    let struck = struck_in_last_bar(&snare, section);
    assert!(struck.contains(&last_beat), "seed {seed}, scene {place}: {struck:?}");
}

#[test]
fn a_twelve_bar_chorus_turns_around_into_the_next_on_its_last_beat() {
    let mut turned = 0;
    for seed in SEEDS {
        let song = MadeSong::of(subgenre(BLUES, JUMP_BLUES), seed);
        for place in turnarounds(&song.chart.sections) {
            assert_turns_around(&song, place, seed);
            turned += 1;
        }
    }
    assert!(turned > 0, "some jump blues chorus turns around into the next");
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
            sections[place + 1].part == SectionKind::Chorus
                && sections[*place].part != SectionKind::Chorus
        });
        silences += into_a_chorus
            .filter(|place| {
                [MSG_WIZARD_KICK_TRACK, MSG_WIZARD_SNARE_TRACK]
                    .iter()
                    .all(|track| rests_on_the_last_beat(&song, *place, track))
            })
            .count();
    }
    assert!(silences > 0, "some rock ballad leads into a chorus with a beat of silence");
}

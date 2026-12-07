// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song the wizard makes into an empty set, for every subgenre it writes and any seed, plays into clips without a
//! problem; every scene lasts as many bars as its section of the chart; the `CHORDS` guide track is muted and comes first; and the drums are each a
//! track of their own.

use std::thread::{spawn, JoinHandle};

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Scene;
use llamatron_model::objects::song_builder::SongBuilder;
use llamatron_names::file_format::TrackSetting;
use llamatron_names::generator_names::{DRAG_AMOUNT, RUSH_AMOUNT, TIMING};
use llamatron_names::genre_names::{ARENA_ROCK, FUNK_GENRE, PUNK, ROCK, SIXTIES_SOUL};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_CRASH_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_KICK_TRACK,
    MSG_WIZARD_RIDE_TRACK, MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TOMS_TRACK,
};
use llamatron_tracker::document::Document;
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::genres::{presets_of, SUBGENRES};
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::{Subgenre, EIGHTHS_IN_A_BAR};
use llamatron_wizard::writing::drummer::tracks_needed;

const SONG: &str = "made by the wizard";
/// The seeds the songs are made from: two, so that a test holds a property that is not one seed's luck.
const SEEDS: [i64; 2] = [1, 17];

/// The choices of an arena rock song left wholly to the subgenre, under a seed.
#[cfg(test)]
fn arena_rock_choices(seed: i64) -> Choices {
    Choices::new(arena_rock(), seed)
}

#[cfg(test)]
fn arena_rock() -> &'static Subgenre {
    presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock")
}

/// A document holding only the song the wizard makes from the choices.
#[cfg(test)]
fn made_document(choices: &Choices) -> Document {
    let empty = Setlist::empty().expect("an empty set");
    let set = make_song(&empty, choices, SONG).expect("the set takes the made song");
    let mut document = Document::new(set, None);
    document.select_song(SONG);
    document
}

/// Holds that a song made from the choices plays into clips, a scene for each section, each scene as long as its
/// section's bars; the label names the song in a failure.
#[cfg(test)]
fn assert_made_song_plays(choices: &Choices, label: &str) {
    let chart = Chart::write(choices);
    let grid = made_document(choices)
        .rendered()
        .unwrap_or_else(|problem| panic!("{label}: {problem}"));
    assert_eq!(grid.rows.len(), chart.sections.len(), "{label}");
    for (row, section) in grid.rows.iter().zip(&chart.sections) {
        let length = row.length().expect("the row has a length");
        let bars = Rational::whole(section.bars() as i128);
        assert_eq!(length, bars, "{label}, {}", row.name);
    }
}

#[test]
fn every_subgenres_made_song_plays_and_every_scene_lasts_its_sections_bars() {
    let mut handles = Vec::new();
    for subgenre in SUBGENRES {
        handles.push(songs_checked_apart(subgenre));
    }
    for handle in handles {
        handle.join().expect("every subgenre's songs play");
    }
}

/// The check that a subgenre's songs play, run on a thread of its own.
#[cfg(test)]
fn songs_checked_apart(subgenre: &'static Subgenre) -> JoinHandle<()> {
    spawn(move || assert_subgenres_songs_play(subgenre))
}

/// Holds that a subgenre's song from each seed plays, each scene as long as its section.
#[cfg(test)]
fn assert_subgenres_songs_play(subgenre: &'static Subgenre) {
    for seed in SEEDS {
        let label = format!("{}, seed {seed}", subgenre.name);
        assert_made_song_plays(&Choices::new(subgenre, seed), &label);
    }
}

#[test]
fn a_made_song_puts_its_muted_guide_first_and_its_drums_apart() {
    let grid = made_document(&arena_rock_choices(SEEDS[0]))
        .rendered()
        .expect("the song plays");
    let first = grid.columns.first().expect("the song has tracks");
    assert_eq!(first.name, MSG_WIZARD_CHORDS_TRACK);
    assert!(first.mute);
    let drums = grid.columns.iter().filter(|column| column.drum).count();
    assert_eq!(drums, tracks_needed(&arena_rock().drums).len());
}

#[test]
fn two_made_songs_in_one_set_save_and_open_again() {
    let empty = Setlist::empty().expect("an empty set");
    let first = make_song(&empty, &arena_rock_choices(SEEDS[0]), SONG).expect("the first song");
    let name = SongBuilder::free_song_name(&first, SONG);
    let both = make_song(&first, &arena_rock_choices(SEEDS[1]), &name).expect("the second song");
    let text = Document::new(both, None).file_text();
    let opened = Setlist::read_text(&text).unwrap_or_else(|problem| panic!("{}", problem.message));
    assert_eq!(opened.song_names(), vec![SONG, name.as_str()]);
}

/// The eighths of a fill into a chorus: two beats from a bridge or a solo, a beat from anything else.
fn fill_eighths_into_a_chorus(from: Part) -> usize {
    let one_beat = 2;
    let two_beats = 4;
    if matches!(from, Part::Bridge | Part::Solo) {
        two_beats
    } else {
        one_beat
    }
}

#[test]
fn the_toms_play_only_in_a_fill_sized_by_its_join() {
    for seed in SEEDS {
        let choices = arena_rock_choices(seed);
        let chart = Chart::write(&choices);
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, &choices, SONG).expect("the made song");
        let song = set.song(SONG).expect("the song");
        for (place, scene) in song.scenes().iter().enumerate() {
            let section = &chart.sections[place];
            let Some(next) = chart.sections.get(place + 1) else {
                continue;
            };
            let clip = scene.clip_slot(MSG_WIZARD_TOMS_TRACK);
            let quieter_or_level = next.energy <= section.energy;
            if section.part == Part::Chorus && quieter_or_level {
                assert!(
                    clip.is_none(),
                    "seed {seed}, scene {place}: no fill out of a chorus"
                );
                continue;
            }
            if next.part != Part::Chorus || section.part == Part::Chorus {
                continue;
            }
            let names = clip
                .expect("a section into a chorus has a fill")
                .pattern_names();
            let pattern = set.pattern(&names[0]).expect("the toms' pattern");
            let fill_starts =
                section.bars() * EIGHTHS_IN_A_BAR - fill_eighths_into_a_chorus(section.part);
            let struck: Vec<usize> = (0..pattern.step_count() as usize)
                .filter(|step| pattern.has_sound(*step))
                .collect();
            assert!(
                !struck.is_empty(),
                "seed {seed}, scene {place}: the toms strike"
            );
            assert!(
                struck.iter().all(|step| *step >= fill_starts),
                "seed {seed}, scene {place}: {struck:?}"
            );
        }
    }
}

/// Whether no riding cymbal of a scene, the hats or the ride, strikes on its first step.
fn cymbals_rest_on_the_one(set: &Setlist, scene: &Scene) -> bool {
    [MSG_WIZARD_HATS_TRACK, MSG_WIZARD_RIDE_TRACK]
        .iter()
        .filter_map(|cymbal| scene.clip_slot(cymbal))
        .filter_map(|clip| set.pattern(&clip.first_pattern_name()))
        .all(|pattern| !pattern.has_sound(0))
}

#[test]
fn the_crash_takes_the_riding_cymbals_place_and_a_quieter_section_has_none() {
    for seed in SEEDS {
        let choices = arena_rock_choices(seed);
        let chart = Chart::write(&choices);
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, &choices, SONG).expect("the made song");
        let song = set.song(SONG).expect("the song");
        for (place, scene) in song.scenes().iter().enumerate() {
            let section = &chart.sections[place];
            if section.part == Part::Ending {
                continue;
            }
            let crashes = scene.clip_slot(MSG_WIZARD_CRASH_TRACK).is_some();
            let quieter = place
                .checked_sub(1)
                .is_some_and(|before| chart.sections[before].energy > section.energy);
            assert!(
                !(quieter && crashes),
                "seed {seed}, scene {place}: a quieter section crashes"
            );
            if !crashes {
                continue;
            }
            assert!(
                cymbals_rest_on_the_one(&set, scene),
                "seed {seed}, scene {place}: a cymbal under the crash"
            );
        }
    }
}

/// A drum track's Timing amount in a made song of a subgenre: how far it drags, or rushes, or None where it has no
/// Timing of that row.
#[cfg(test)]
fn timing_amount(subgenre: &'static Subgenre, track: &str, row: &str) -> Option<i64> {
    let empty = Setlist::empty().ok()?;
    let set = make_song(&empty, &Choices::new(subgenre, SEEDS[0]), SONG).ok()?;
    let song = set.song(SONG)?;
    song.track(track)
        .and_then(|held| held.stored_value(TrackSetting::BUILT_IN))
        .and_then(|built_ins| built_ins.get(TIMING))
        .and_then(|timing| timing.get(row))
        .and_then(Data::as_i64)
}

#[test]
fn a_drummers_feel_moves_each_drum_track_on_its_timing_tab() {
    let laid_back = presets_of(FUNK_GENRE, SIXTIES_SOUL).expect("the wizard writes sixties soul");
    let snare = timing_amount(laid_back, MSG_WIZARD_SNARE_TRACK, DRAG_AMOUNT);
    let kick = timing_amount(laid_back, MSG_WIZARD_KICK_TRACK, DRAG_AMOUNT);
    assert!(snare > kick && kick.is_some(), "{snare:?} against {kick:?}");
    let pushed = presets_of(ROCK, PUNK).expect("the wizard writes punk");
    assert!(timing_amount(pushed, MSG_WIZARD_SNARE_TRACK, RUSH_AMOUNT).is_some());
    let on_the_beat = arena_rock();
    assert_eq!(
        timing_amount(on_the_beat, MSG_WIZARD_SNARE_TRACK, DRAG_AMOUNT),
        None
    );
}

#[test]
fn the_same_choices_make_the_same_chart() {
    for seed in SEEDS {
        let first = Chart::write(&arena_rock_choices(seed));
        let again = Chart::write(&arena_rock_choices(seed));
        assert_eq!(first.frame, again.frame);
        assert_eq!(first.sections, again.sections);
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song the wizard makes into an empty set, for every subgenre it writes and any seed, plays into clips without a
//! problem; every scene lasts as many bars as its section of the chart; the `CHORDS` guide track is muted and comes first; and the drums are each a
//! track of their own.

use std::thread::{spawn, JoinHandle};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::constants::generators::TIMING;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::constants::genres::{
    ARENA_ROCK, FUNK_GENRE, HARD_ROCK, PUNK, ROCK, SIXTIES_SOUL,
};
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::{presets_of, SUBGENRES};
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::writing::drummer::tracks_needed;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_KICK_TRACK, MSG_WIZARD_SNARE_TRACK,
};
use llamatron_tracker::document::Document;

const SONG: &str = "made by the wizard";
/// The seeds the songs are made from: two, so that a test holds a property that is not one seed's luck.
const SEEDS: [i64; 2] = [1, 17];

/// The choices of an arena rock song left wholly to the subgenre, under a seed.
#[cfg(test)]
fn arena_rock_choices(seed: i64) -> WizardChoices {
    WizardChoices::new(arena_rock(), seed)
}

#[cfg(test)]
fn arena_rock() -> &'static Subgenre {
    presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock")
}

/// A document holding only the song the wizard makes from the choices.
#[cfg(test)]
fn made_document(choices: &WizardChoices) -> Document {
    let empty = Setlist::empty().expect("an empty set");
    let set = make_song(&empty, choices, SONG).expect("the set takes the made song");
    let mut document = Document::new(set, None);
    document.select_song(SONG);
    document
}

/// Holds that a song made from the choices plays into clips, a scene for each section, each scene as long as its
/// section's bars; the label names the song in a failure.
#[cfg(test)]
fn assert_made_song_plays(choices: &WizardChoices, label: &str) {
    let chart = Chart::write(choices);
    let grid = made_document(choices)
        .rendered(Some(TEST_SEED))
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
        assert_made_song_plays(&WizardChoices::new(subgenre, seed), &label);
    }
}

#[test]
fn a_made_song_puts_its_muted_guide_first_and_its_drums_apart() {
    let grid = made_document(&arena_rock_choices(SEEDS[0]))
        .rendered(Some(TEST_SEED))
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
    let name = first.free_name(SetSectionWords::SONGS, SONG);
    let both = make_song(&first, &arena_rock_choices(SEEDS[1]), &name).expect("the second song");
    let text = Document::new(both, None).file_text();
    let opened = Setlist::read_text(&text).unwrap_or_else(|problem| panic!("{}", problem.message));
    assert_eq!(opened.song_names(), vec![SONG, name.as_str()]);
}

/// A drum track's Timing amount in a made song of a subgenre: how far it drags, or rushes, or None where it has no
/// Timing of that row.
#[cfg(test)]
fn timing_amount(subgenre: &'static Subgenre, track: &str, part: TimingPart) -> Option<i64> {
    let empty = Setlist::empty().ok()?;
    let set = make_song(&empty, &WizardChoices::new(subgenre, SEEDS[0]), SONG).ok()?;
    let song = set.song(SONG)?;
    song.track(track)?.built_in(TIMING)?.own(part.percent()?)
}

#[test]
fn a_drummers_feel_moves_each_drum_track_on_its_timing_tab() {
    let laid_back = presets_of(ROCK, HARD_ROCK).expect("the wizard writes hard rock");
    let snare = timing_amount(laid_back, MSG_WIZARD_SNARE_TRACK, TimingPart::Drag);
    let kick = timing_amount(laid_back, MSG_WIZARD_KICK_TRACK, TimingPart::Drag);
    assert!(snare > kick && kick.is_some(), "{snare:?} against {kick:?}");
    let soul = presets_of(FUNK_GENRE, SIXTIES_SOUL).expect("the wizard writes sixties soul");
    let soul_snare = timing_amount(soul, MSG_WIZARD_SNARE_TRACK, TimingPart::Drag);
    assert!(soul_snare.is_some() && soul_snare < snare, "{soul_snare:?} against {snare:?}");
    assert_eq!(timing_amount(soul, MSG_WIZARD_KICK_TRACK, TimingPart::Drag), None);
    let pushed = presets_of(ROCK, PUNK).expect("the wizard writes punk");
    assert!(timing_amount(pushed, MSG_WIZARD_SNARE_TRACK, TimingPart::Rush).is_some());
    let on_the_beat = arena_rock();
    assert_eq!(timing_amount(on_the_beat, MSG_WIZARD_SNARE_TRACK, TimingPart::Drag), None);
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

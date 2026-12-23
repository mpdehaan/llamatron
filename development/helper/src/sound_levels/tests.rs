// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The levels of a small song played offline: a tune and two drums, all on built-in synths.

use llamatron_core::data::Data;
use llamatron_document::testing::sets::read_set;
use llamatron_document::Document;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_synthesis::dsp::testing::loudness::{lufs, power_at};

use super::levels::SongLevels;
use super::set_report::{drum_rows, BETWEEN_COLUMNS};

/// A song of a tune, a drum hit twice and a drum hit once, in a set the tests of the drums' sounds start from too.
const DRUMS_AND_A_TUNE: &str = "pages/drum_voices.yml";
const DRUM: &str = "hit drum";
const BEAT: &str = "hit beat";
/// The kit's pattern, and an open hat with a velocity of its own and a closed hat with none, put in it.
const KIT_BEAT: &str = "kit beat";
const KIT_HITS: [(i64, HitVelocity); 2] = [
    (46, HitVelocity::Own(WRITTEN_VELOCITY)),
    (42, HitVelocity::Default),
];
/// The drum's hits and the song's Default velocity, which they play at.
const HITS: usize = 2;
const DEFAULT_VELOCITY: f64 = 100.0;
/// A velocity written in the drum's pattern, in place of the song's.
const WRITTEN_VELOCITY: i64 = 60;
/// The tracks with no hits: the tune, and a kit whose pattern is empty.
const SILENT_TRACKS: usize = 2;
/// Where a drum's row says what sets its velocity.
const VELOCITY_SOURCE_COLUMN: usize = 6;
/// How far the players' powers together may be from the band's, in decibels: their sounds meet in and out of phase.
const NEAR: f64 = 0.5;

fn drums_and_a_tune() -> Document {
    Document::new(read_set(DRUMS_AND_A_TUNE), None)
}

fn levels_of(document: &Document) -> SongLevels {
    SongLevels::of_song(document, COMPARISON_SEED).expect("the song plays")
}

/// What is said to set the velocity of a drum.
fn velocity_source(document: &Document, drum: &str) -> String {
    let rows = drum_rows("a set", document, &levels_of(document));
    let row = rows
        .iter()
        .find(|row| row.contains(drum))
        .expect("the drum's row");
    row.split(BETWEEN_COLUMNS)
        .nth(VELOCITY_SOURCE_COLUMN)
        .expect("what sets the velocity")
        .to_string()
}

#[test]
fn the_players_alone_add_up_to_the_band() {
    let levels = levels_of(&drums_and_a_tune());
    let powers = levels
        .tracks
        .iter()
        .map(|track| power_at(track.scenes[0].whole));
    let together = lufs(powers.sum());
    let band = levels.band[0].unguarded.whole;
    assert!(
        (together - band).abs() < NEAR,
        "together {together}, the band {band}"
    );
}

#[test]
fn a_drums_hits_are_counted_with_their_velocity_and_pass_the_drum_that_rests() {
    let levels = levels_of(&drums_and_a_tune());
    let drum = levels
        .tracks
        .iter()
        .find(|track| track.name == DRUM)
        .expect("the drum");
    let hits = &drum.hits[0];
    assert_eq!(
        (hits.scene, hits.count, hits.velocity),
        (0, HITS, DEFAULT_VELOCITY)
    );
    let no_hits = levels.tracks.iter().filter(|track| track.hits.is_empty());
    assert_eq!(no_hits.count(), SILENT_TRACKS);
}

#[test]
fn a_drums_row_says_what_sets_its_velocity() {
    let mut document = drums_and_a_tune();
    assert_eq!(
        velocity_source(&document, DRUM),
        "the song's Default velocity"
    );
    document.change_set(|set| {
        let beat = set.pattern_mut(BEAT).expect("the beat");
        beat.set_value(
            PatternRowWords::VELOCITY,
            0,
            Some(Data::whole(WRITTEN_VELOCITY)),
        )
        .expect("a velocity");
    });
    assert_eq!(velocity_source(&document, DRUM), "the pattern");
}

#[test]
fn a_kits_drums_are_told_apart_each_with_what_sets_its_velocity() {
    let mut document = drums_and_a_tune();
    document.change_set(|set| {
        let beat = set.pattern_mut(KIT_BEAT).expect("the kit's beat");
        for (sound, velocity) in KIT_HITS {
            let hit = KitHit {
                velocity,
                ..NEW_HIT
            };
            beat.set_hit(sound, 0, Some(hit)).expect("a hit");
        }
    });
    assert_eq!(velocity_source(&document, "open hat"), "the pattern");
    assert_eq!(
        velocity_source(&document, "closed hat"),
        "the song's Default velocity"
    );
}

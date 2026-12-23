// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The players of a song the wizard makes, in every style: each plays a sound whose range is known, and the lead's solo
//! sounds the notes it is written in, whatever chord is under them, inside its instrument's range.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::timing::timed_events;
use llamatron_model::objects::instrument::sound_ranges::sound_range;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_playback::testing::rendered_song;
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::band_choices::BandMember;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::last_chorus::Pitches;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_tests::exported_track_id;

const SEEDS: [i64; 2] = [1, 17];
/// The octaves a line is tried in to say whether it fits an instrument's range at all.
const OCTAVES_AWAY: std::ops::RangeInclusive<i64> = -3..=3;

/// A solo of a made song: the pitches it is written in, before the octaves that bring it to its instrument, and those
/// heard, in order.
struct HeardSolo {
    written: Vec<i64>,
    heard: Vec<i64>,
}

/// The player who solos in a song, where it has one.
fn lead_of(chart: &Chart) -> Option<&BandMember> {
    chart.band.iter().find(|member| member.style.role == PlayerRole::LeadFills)
}

/// Every solo of the song a subgenre makes from a seed.
fn solos_of(subgenre: &'static Subgenre, seed: i64) -> Vec<HeardSolo> {
    let chart = Chart::write(&WizardChoices::new(subgenre, seed));
    let Some(lead) = lead_of(&chart) else {
        return Vec::new();
    };
    let song = rendered_song(&wizard_song(subgenre, seed), Some(TEST_SEED)).expect("it plays");
    let track = exported_track_id(&song, lead.style.track);
    let pitches = Pitches::of(chart.frame.key, chart.frame.shape());
    let sections = song.rows.iter().zip(&chart.sections);
    let solos = sections.filter(|(_, section)| section.part == SectionKind::Solo);
    let solo = solos.filter_map(|(row, section)| {
        let notes = timed_events(row.clip_of(track)?).expect("the solo's notes").0;
        Some(HeardSolo {
            written: section.solo.iter().map(|note| pitches.midi_of(note.step)).collect(),
            heard: notes.iter().map(|note| note.midi_number).collect(),
        })
    });
    solo.collect()
}

/// Every solo of every subgenre's songs, each with its song's subgenre and seed.
fn every_solo() -> Vec<(&'static Subgenre, i64, HeardSolo)> {
    let songs = SUBGENRES.iter().flat_map(|subgenre| SEEDS.map(|seed| (*subgenre, seed)));
    let solos = songs.flat_map(|(subgenre, seed)| {
        solos_of(subgenre, seed).into_iter().map(move |solo| (subgenre, seed, solo))
    });
    let solos: Vec<_> = solos.collect();
    assert!(!solos.is_empty(), "some song has a solo");
    solos
}

/// The pitches of a line, one that sounds again before another does once: a busy player strikes a long note again.
fn without_repeats(pitches: &[i64]) -> Vec<i64> {
    let mut once = pitches.to_vec();
    once.dedup();
    once
}

/// The half steps each note of a solo is heard away from where it is written, each different distance once.
fn distances_moved(solo: &HeardSolo) -> Vec<i64> {
    let (heard, written) = (without_repeats(&solo.heard), without_repeats(&solo.written));
    assert_eq!(heard.len(), written.len(), "no note is added or left out");
    let pairs = heard.iter().zip(&written);
    let mut moved: Vec<i64> = pairs.map(|(heard, written)| heard - written).collect();
    moved.sort();
    moved.dedup();
    moved
}

#[test]
fn every_player_of_every_style_plays_a_sound_whose_range_is_known() {
    for subgenre in SUBGENRES {
        for member in Chart::write(&WizardChoices::new(subgenre, SEEDS[0])).band {
            let track = member.style.track;
            assert!(sound_range(member.sound).is_some(), "{}: {track}", subgenre.name);
        }
    }
}

#[test]
fn a_solo_sounds_the_notes_it_is_written_in_moved_only_by_whole_octaves() {
    for (subgenre, seed, solo) in every_solo() {
        let name = subgenre.name;
        let moved = distances_moved(&solo);
        let is_one_octave =
            |moved: &[i64]| matches!(moved, [one] if one % HALF_STEPS_PER_OCTAVE == 0);
        assert!(is_one_octave(&moved), "{name}, seed {seed}: notes moved by {moved:?}");
    }
}

#[test]
fn a_solo_is_heard_inside_its_instruments_range_wherever_some_octave_fits_it() {
    for (subgenre, seed, solo) in every_solo() {
        let chart = Chart::write(&WizardChoices::new(subgenre, seed));
        let lead = lead_of(&chart).expect("the player who solos");
        let range = sound_range(lead.sound).expect("the lead's range");
        let is_inside = |octaves: i64| {
            let moved = |pitch: &i64| pitch + octaves * HALF_STEPS_PER_OCTAVE;
            solo.heard.iter().all(|pitch| range.contains(&moved(pitch)))
        };
        let fits_an_octave = OCTAVES_AWAY.into_iter().any(is_inside);
        assert_eq!(
            is_inside(0),
            fits_an_octave,
            "{}, seed {seed}: {:?}",
            subgenre.name,
            solo.heard
        );
    }
}

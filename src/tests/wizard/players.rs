// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The players of a song the wizard makes, in every style: each plays a sound whose range is known, and the lead's solo
//! is written so that its Musician's Range brings it inside its instrument's.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::testing::test_names::MADE_BY_THE_WIZARD;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::timing::timed_events;
use llamatron_model::objects::generators::constants::generators::MUSICIAN;
use llamatron_model::objects::generators::CHORDS_FROM;
use llamatron_model::objects::instrument::sound_ranges::sound_range;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_playback::testing::rendered_song;
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_tests::{exported_track_id, track_id};

const SEEDS: [i64; 2] = [1, 17];
/// The octaves a line is tried in to say whether it fits an instrument's range at all.
const OCTAVES_AWAY: std::ops::RangeInclusive<i64> = -3..=3;

/// A song a subgenre makes from a seed whose lead's Musician follows no chords, so that the lead is heard as it is
/// written but for its Musician's Range.
#[cfg(test)]
fn song_with_the_lead_as_written(subgenre: &'static Subgenre, seed: i64, lead: &str) -> Document {
    let mut set = wizard_song(subgenre, seed).setlist().clone();
    let song = set.song_mut(MADE_BY_THE_WIZARD).expect("the song");
    let id = track_id(song, lead);
    let track = song.track_mut(id).expect("the lead's track");
    let mut musician = track.built_in(MUSICIAN).expect("the lead's Musician");
    musician.set(&CHORDS_FROM, None).expect("no chords");
    track.set_built_in(MUSICIAN, Some(&musician)).expect("the Musician");
    let mut document = Document::new(set, None);
    document.select_song(MADE_BY_THE_WIZARD);
    document
}

/// Holds that every note of the lead's solos in a song a subgenre makes from a seed is written so that it is heard
/// inside its instrument's range, unless the solo is wider than the range in every octave; and gives how many notes
/// there are.
#[cfg(test)]
fn assert_solos_in_range(subgenre: &'static Subgenre, seed: i64) -> usize {
    let chart = Chart::write(&WizardChoices::new(subgenre, seed));
    let lead = chart.band.iter().find(|member| member.style.role == PlayerRole::LeadFills);
    let Some(lead) = lead else {
        return 0;
    };
    let range = sound_range(lead.sound).expect("the lead's range");
    let document = song_with_the_lead_as_written(subgenre, seed, lead.style.track);
    let grid = rendered_song(&document, Some(TEST_SEED)).expect("it plays");
    let track = exported_track_id(&grid, lead.style.track);
    let sections = grid.rows.iter().zip(&chart.sections);
    let solos = sections.filter(|(_, section)| section.part == SectionKind::Solo);
    let heard: Vec<i64> = solos
        .filter_map(|(row, _)| row.clip_of(track))
        .flat_map(|clip| timed_events(clip).expect("the solo's notes").0)
        .map(|note| note.midi_number)
        .collect();
    let is_inside = |octaves: i64| {
        heard.iter().all(|pitch| range.contains(&(pitch + octaves * HALF_STEPS_PER_OCTAVE)))
    };
    let fits_an_octave = OCTAVES_AWAY.into_iter().any(is_inside);
    assert_eq!(is_inside(0), fits_an_octave, "{}, seed {seed}: {heard:?}", subgenre.name);
    heard.len()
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
fn a_leads_solo_is_written_for_its_range_setting_to_bring_it_inside_its_instruments_range() {
    let songs = SUBGENRES.iter().flat_map(|subgenre| SEEDS.map(|seed| (*subgenre, seed)));
    let heard: usize = songs.map(|(subgenre, seed)| assert_solos_in_range(subgenre, seed)).sum();
    assert!(heard > 0, "some song has a solo");
}

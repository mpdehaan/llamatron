// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choices reach the song: any seven-note scale chosen for any subgenre is the song's, a person's own form
//! is the song's scenes, a player left out has no clip anywhere, a Musician setting a person sets comes over the
//! player's type, the energy curve shapes each section's Energy, and a higher Contrast widens the steps a kind of
//! section takes at its returns.

use std::thread::{spawn, JoinHandle};

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::plain::PlainValue;
use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::Rational;
use llamatron_model::objects::generators::musician::LOOSENESS;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_model::values::scale::ScaleType;
use llamatron_playback::testing::rendered_song;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{member, WizardChoices, CONTRAST, ENERGY_CURVE, SCALE};
use llamatron_song_writing::energy::EnergyCurve;
use llamatron_song_writing::form::section;
use llamatron_song_writing::genres::{presets_of, SUBGENRES};
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;

const SONG: &str = "chosen song";
const SEEDS: [i64; 2] = [1, 17];
const VERSE_BARS: usize = 4;
const CHORUS_BARS: usize = 8;
const LOOSE: i64 = 3;
const LOW_CONTRAST: i64 = 2;
const HIGH_CONTRAST: i64 = 9;

#[cfg(test)]
fn choices_of(seed: i64) -> WizardChoices {
    let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    WizardChoices::new(subgenre, seed)
}

#[cfg(test)]
fn made_set(choices: &WizardChoices) -> Setlist {
    let empty = Setlist::empty().expect("an empty set");
    make_song(&empty, choices, SONG).expect("the made song")
}

/// The spread of a chart's Energy, the loudest section's less the quietest's.
#[cfg(test)]
fn spread(chart: &Chart) -> i64 {
    let energies: Vec<i64> = chart.sections.iter().map(|section| section.energy).collect();
    energies.iter().max().unwrap_or(&0) - energies.iter().min().unwrap_or(&0)
}

#[test]
fn any_seven_note_scale_chosen_for_any_subgenre_is_the_songs() {
    let mut handles = Vec::new();
    for (subgenre, scale) in SUBGENRES.iter().cycle().zip(ScaleType::seven_note_types()) {
        handles.push(scale_checked_apart(subgenre, scale));
    }
    for handle in handles {
        handle.join().expect("every scale is its song's");
    }
}

/// The check that a scale is its song's, run on a thread of its own.
fn scale_checked_apart(subgenre: &'static Subgenre, scale: ScaleType) -> JoinHandle<()> {
    spawn(move || assert_scale_is_the_songs(subgenre, scale))
}

/// Holds that a scale chosen for a subgenre is the chart's scale, and that the song is made.
fn assert_scale_is_the_songs(subgenre: &'static Subgenre, scale: ScaleType) {
    let mut choices = WizardChoices::new(subgenre, SEEDS[0]);
    assert!(choices.set(&SCALE, Some(scale.file_name())).is_ok());
    let chart = Chart::write(&choices);
    assert_eq!(chart.frame.scale_kind(), scale.file_name(), "{}", subgenre.name);
    let empty = Setlist::empty().expect("an empty set");
    let made = make_song(&empty, &choices, SONG);
    assert!(made.is_ok(), "{} in {}", subgenre.name, scale.file_name());
}

#[test]
fn a_persons_own_form_is_the_songs_scenes() {
    let mut choices = choices_of(SEEDS[0]);
    let own = vec![
        ChosenSection::of_form(section(SectionKind::Verse, VERSE_BARS)),
        ChosenSection::of_form(section(SectionKind::Chorus, CHORUS_BARS)),
    ];
    choices.set_form(Some(own));
    let mut document = Document::new(made_set(&choices), None);
    document.select_song(SONG);
    let grid = rendered_song(&document, Some(TEST_SEED)).expect("the song plays");
    let lengths: Vec<Rational> =
        grid.rows.iter().map(|row| row.length().expect("a length")).collect();
    let bars = [VERSE_BARS, CHORUS_BARS].map(|bars| Rational::whole(bars as i128));
    assert_eq!(lengths, bars.to_vec());
}

#[test]
fn a_player_left_out_has_no_clip_anywhere() {
    let mut choices = choices_of(SEEDS[0]);
    let left_out = 0;
    if let Some(player) = choices.player_mut(left_out) {
        assert!(player.set(&member::PLAYS, Some(false)).is_ok());
    }
    let track = choices.subgenre().players[left_out].track;
    let set = made_set(&choices);
    let song = set.song(SONG).expect("the song");
    let track = track_named(song, track);
    let has_clip = |scene: &&Scene| track.is_some_and(|track| scene.clip_slot(track).is_some());
    let clips = song.scenes().iter().filter(has_clip).count();
    assert_eq!(clips, 0);
}

#[test]
fn a_musician_setting_a_person_sets_comes_over_the_players_type() {
    let mut choices = choices_of(SEEDS[0]);
    let player = 0;
    if let Some(choice) = choices.player_mut(player) {
        assert!(choice.set(&LOOSENESS, Some(LOOSE)).is_ok());
    }
    assert_eq!(choices.players()[player].own(&LOOSENESS), Some(LOOSE));
    let chart = Chart::write(&choices);
    let played: Vec<&PlainValue> = chart.band[player]
        .touch
        .iter()
        .filter(|(setting, _)| *setting == LOOSENESS.id())
        .map(|(_, value)| value)
        .collect();
    assert_eq!(played, vec![&PlainValue::Whole(LOOSE)]);
}

#[test]
fn the_arc_shapes_each_sections_energy() {
    for seed in SEEDS {
        let mut level = choices_of(seed);
        assert!(level.set(&ENERGY_CURVE, Some(EnergyCurve::Steady)).is_ok());
        let mut loud_choruses = choices_of(seed);
        assert!(loud_choruses.set(&ENERGY_CURVE, Some(EnergyCurve::HighEnergyChoruses)).is_ok());
        let level_chart = Chart::write(&level);
        let loud_chart = Chart::write(&loud_choruses);
        assert!(spread(&loud_chart) > spread(&level_chart), "seed {seed}");
    }
}

/// How far a song's verses rise through it at a Contrast, its energy curve a stepped rise.
fn rise_of_the_verses(seed: i64, contrast: i64) -> i64 {
    let mut choices = choices_of(seed);
    assert!(choices.set(&ENERGY_CURVE, Some(EnergyCurve::SteppedRise)).is_ok());
    assert!(choices.set(&CONTRAST, Some(contrast)).is_ok());
    let chart = Chart::write(&choices);
    let verses = chart.sections.iter().filter(|section| section.part == SectionKind::Verse);
    let energies: Vec<i64> = verses.map(|section| section.energy).collect();
    energies.iter().max().unwrap_or(&0) - energies.first().unwrap_or(&0)
}

#[test]
fn a_higher_contrast_widens_the_rise_from_one_verse_to_the_next() {
    for seed in SEEDS {
        let (low, high) =
            (rise_of_the_verses(seed, LOW_CONTRAST), rise_of_the_verses(seed, HIGH_CONTRAST));
        assert!(high > low, "seed {seed}: {low}, {high}");
    }
}

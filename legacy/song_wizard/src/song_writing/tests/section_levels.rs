// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The levels of a made song's players, as their Musicians' Sections tables say them: in every style, each player and
//! the drummer sits out the kinds of section the chart leaves it out of and plays softer where the sections' Energy has
//! it quiet and another of the band louder, and the row of a kind whose levels the song's choices leave alone stays as it is.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::musician::SectionForm;
use llamatron_model::objects::generators::constants::generators::MUSICIAN;
use llamatron_model::objects::generators::musician::{section, PLAYED, PLAYS};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_song_writing::band::{Intensity, RhythmPlayer, STATES};
use llamatron_song_writing::chart::{Section, SectionKind};
use llamatron_song_writing::choices::{WizardChoices, ENERGY_CURVE};
use llamatron_song_writing::energy::EnergyCurve;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::writing::drummer::tracks_needed;

use crate::made_song::MadeSong;

const SEEDS: [i64; 2] = [1, 17];

/// A row of a Sections table: how the player plays a kind of section, or None where it sits the kind out.
type SectionRow = Option<SectionForm>;

/// A track of a made song, by name, and the row of each kind of section the song has, as the chart says it.
type TrackRows = (&'static str, Vec<(SectionKind, SectionRow)>);

/// The row that says some levels: softer where every section played is quiet, whole where one is not.
fn row_of(levels: &[Option<Intensity>]) -> SectionRow {
    let is_loud = |level: &Intensity| *level != Intensity::Quiet;
    let plays_loud = levels.iter().flatten().any(is_loud);
    let plays = levels.iter().any(Option::is_some);
    let played = if plays_loud { SectionForm::Whole } else { SectionForm::Softer };
    plays.then_some(played)
}

/// The row a Musician has for a kind of section.
fn row_in(musician: &GeneratorSettings, kind: SectionKind) -> SectionRow {
    let row = section(musician, kind.word());
    row.get(&PLAYS).then(|| row.get(&PLAYED))
}

/// The kinds of section a song has, each with the row that says a player's levels in the sections of the kind.
fn rows_of(
    made: &MadeSong,
    level: impl Fn(&Section) -> Option<Intensity>,
) -> Vec<(SectionKind, SectionRow)> {
    let mut rows = Vec::new();
    for kind in SectionKind::ALL {
        let sections = made.chart.sections.iter().filter(|section| section.part == *kind);
        let levels: Vec<Option<Intensity>> = sections.map(&level).collect();
        if !levels.is_empty() {
            rows.push((*kind, row_of(&levels)));
        }
    }
    rows
}

/// The state an Energy gives a player who enters each state at some Energy: the quietest under the first.
fn state_from(enters: &[i64], energy: i64) -> Intensity {
    let reached = STATES.iter().zip(enters).rfind(|(_, enters)| energy >= **enters);
    reached.map_or(Intensity::Quiet, |(state, _)| *state)
}

/// The rows a song's chart says for every player's track and every drum track.
fn charted_rows(made: &MadeSong) -> Vec<TrackRows> {
    let mut tracks: Vec<TrackRows> = Vec::new();
    for (place, member) in made.chart.band.iter().enumerate() {
        let rows = rows_of(made, |section| {
            made.chart.level(place, section)?;
            Some(state_from(&member.style.enters, section.energy))
        });
        tracks.push((member.style.track, rows));
    }
    let drummer = rows_of(made, |section| {
        let plays = made.chart.level_of(RhythmPlayer::Drummer, section).is_some();
        plays.then(|| state_from(&made.chart.drummer.style.enters, section.energy))
    });
    let kit = tracks_needed(&made.chart).into_iter().map(|track| track.track_name());
    tracks.extend(kit.map(|track| (track, drummer.clone())));
    let kinds = tracks.first().map_or(0, |(_, rows)| rows.len());
    for kind in 0..kinds {
        make_whole_where_all_are_quiet(&mut tracks, kind);
    }
    tracks
}

/// The rows of a kind of section, by its place among the song's, whole in place of softer where every player who plays
/// it is quiet: softer is under the others, and there no one plays louder.
fn make_whole_where_all_are_quiet(tracks: &mut [TrackRows], kind: usize) {
    let is_whole = |(_, rows): &TrackRows| rows[kind].1 == Some(SectionForm::Whole);
    if tracks.iter().any(is_whole) {
        return;
    }
    for (_, rows) in tracks {
        rows[kind].1 = rows[kind].1.map(|_| SectionForm::Whole);
    }
}

/// Every Musician a track's clips play through: the track's own, and those built into its clips.
fn musicians_of(made: &MadeSong, track: &str) -> Vec<GeneratorSettings> {
    let Some(id) = made.track(track) else {
        return Vec::new();
    };
    let own = made.song().track(id).and_then(|track| track.built_in(MUSICIAN));
    let slots = made.song().scenes().iter().filter_map(|scene| scene.clip_slot(id));
    own.into_iter().chain(slots.filter_map(|slot| slot.built_in(MUSICIAN))).collect()
}

/// Checks that every Musician of every player of a song has the rows the song's chart says.
fn assert_rows_agree(made: &MadeSong, song: &str) {
    for (track, charted) in charted_rows(made) {
        let musicians = musicians_of(made, track);
        assert!(!musicians.is_empty(), "{song}: {track} has a Musician");
        for musician in musicians {
            let shown: Vec<(SectionKind, SectionRow)> =
                charted.iter().map(|(kind, _)| (*kind, row_in(&musician, *kind))).collect();
            assert_eq!(shown, charted, "{song}: {track}");
        }
    }
}

#[test]
fn every_players_sections_table_agrees_with_the_chart_in_every_style() {
    for (subgenre, seed) in SUBGENRES.iter().flat_map(|style| SEEDS.map(|seed| (*style, seed))) {
        assert_rows_agree(
            &MadeSong::of(subgenre, seed),
            &format!("{}, seed {seed}", subgenre.name),
        );
    }
}

/// How many rows of the players' Sections tables differ between two songs, each held to differ only where the levels
/// the charts have for the player in the kind of section do.
fn rows_changed(one: &MadeSong, other: &MadeSong) -> usize {
    let mut changed = 0;
    let other_rows = charted_rows(other);
    for (track, rows) in &charted_rows(one) {
        let Some((_, others)) = other_rows.iter().find(|(name, _)| name == track) else {
            continue;
        };
        let (before, after) = (musicians_of(one, track), musicians_of(other, track));
        for ((kind, row), (_, other_row)) in rows.iter().zip(others) {
            let is_changed = row_in(&before[0], *kind) != row_in(&after[0], *kind);
            assert_eq!(is_changed, row != other_row, "{track}, {kind:?}");
            changed += usize::from(is_changed);
        }
    }
    changed
}

/// A song with an energy curve chosen, its other choices the ones given.
fn with_curve(mut choices: WizardChoices, curve: EnergyCurve) -> MadeSong {
    assert!(choices.set(&ENERGY_CURVE, Some(curve)).is_ok(), "an energy curve");
    MadeSong::from_choices(&choices)
}

#[test]
fn another_energy_curve_changes_the_rows_of_the_kinds_whose_levels_it_changes_and_no_other() {
    let mut changed = 0;
    for (subgenre, seed) in SUBGENRES.iter().flat_map(|style| SEEDS.map(|seed| (*style, seed))) {
        let choices = WizardChoices::new(subgenre, seed);
        let first = with_curve(choices.clone(), EnergyCurve::GradualBuild);
        changed += rows_changed(&first, &with_curve(choices, EnergyCurve::HighEnergyChoruses));
    }
    assert!(changed > 0, "some level changes");
}

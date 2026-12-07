// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum grooves the drumming research corrected (WIZ-26.18), held where a style's identity rests on them: punk's
//! strong and full states play the two-beat, the kick on every beat and the snare on every and; the shuffles' kick
//! never drives every eighth; New Orleans's kick falls on one and three; and sixties soul's medium state keeps the
//! plain backbeat on two and four; and disco's open hat plays on every offbeat in every state. On the finer grid, funk
//! plays sixteenths, its kick on the "a" of one and of two, ghost notes on the "e" and the "a", and the hat opening
//! just before the backbeat; the slow blues's riding cymbal plays three to a beat; and New Orleans's second bar adds
//! the heavy fourth beat.

use llamatron_names::genre_names::{
    BLUES, DISCO, FUNK, FUNK_GENRE, NEW_ORLEANS, PUNK, ROCK, SHUFFLE, SIXTIES_SOUL, SLOW_BLUES,
    TEXAS_SHUFFLE,
};
use llamatron_wizard::band::State;
use llamatron_wizard::drums::{Drum, DrumStyle};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::grid::Grid;
use llamatron_wizard::subgenre::EIGHTHS_IN_A_BAR;
use llamatron_wizard::touch::Beats;

/// The eighths of a bar on a beat, and those between, as a beat's two halves.
const EIGHTHS_IN_A_BEAT: usize = 2;
/// The eighths of beats one and three.
const ONE_AND_THREE: [usize; 2] = [0, 4];
/// The eighths of two and four.
const TWO_AND_FOUR: [usize; 2] = [2, 6];
/// Funk's sixteenths: the kick's "a" of one and of two, the snare's ghost notes on the "e" and the "a", and the
/// sixteenths of the "a" just before each backbeat.
const FUNK_KICK_AS: [usize; 2] = [3, 7];
const FUNK_GHOSTS: [usize; 4] = [1, 7, 9, 15];
const BEFORE_THE_BACKBEATS: [usize; 2] = [3, 11];
/// The eighth of beat four.
const BEAT_FOUR: usize = 6;

fn drums_of(genre: &str, subgenre: &str) -> Option<&'static DrumStyle> {
    presets_of(genre, subgenre).map(|style| &style.drums)
}

const WRITES_THE_STYLE: &str = "the wizard writes the style";

/// The steps of a bar a figure strikes, eighths or the grid's own steps as the bar is written.
fn struck(beats: Beats) -> Vec<usize> {
    (0..beats.len())
        .filter(|place| beats[*place].is_some())
        .collect()
}

#[test]
fn punks_strong_and_full_states_play_the_two_beat() {
    let drums = drums_of(ROCK, PUNK).expect(WRITES_THE_STYLE);
    let on_the_beats: Vec<usize> = (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    let on_the_ands: Vec<usize> = (1..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    for state in [State::Strong, State::Full] {
        let bar = &drums.bars[state.index()];
        assert_eq!(struck(bar.kick), on_the_beats, "{state:?}");
        assert_eq!(struck(bar.backbeat_beats), on_the_ands, "{state:?}");
    }
}

#[test]
fn a_shuffles_kick_never_drives_every_eighth() {
    for subgenre in [SHUFFLE, TEXAS_SHUFFLE] {
        for bar in &drums_of(BLUES, subgenre).expect(WRITES_THE_STYLE).bars {
            assert!(struck(bar.kick).len() < EIGHTHS_IN_A_BAR, "{subgenre}");
        }
    }
}

#[test]
fn the_second_lines_kick_falls_on_one_and_three() {
    for bar in &drums_of(FUNK_GENRE, NEW_ORLEANS)
        .expect(WRITES_THE_STYLE)
        .bars
    {
        assert_eq!(struck(bar.kick), ONE_AND_THREE.to_vec());
    }
}

#[test]
fn sixties_souls_medium_state_keeps_the_plain_backbeat() {
    let drums = drums_of(FUNK_GENRE, SIXTIES_SOUL).expect(WRITES_THE_STYLE);
    let bar = &drums.bars[State::Medium.index()];
    assert_eq!(struck(bar.backbeat_beats), TWO_AND_FOUR.to_vec());
}

#[test]
fn discos_open_hat_plays_on_every_offbeat_in_every_state() {
    let on_the_ands: Vec<usize> = (1..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    for bar in &drums_of(FUNK_GENRE, DISCO).expect(WRITES_THE_STYLE).bars {
        let pieces = bar.pieces();
        let open_hat = pieces.iter().find(|(drum, _)| *drum == Drum::OpenHat);
        let struck_ands = open_hat.map(|(_, beats)| struck(beats));
        assert_eq!(struck_ands, Some(on_the_ands.clone()));
    }
}

#[test]
fn funk_plays_sixteenths_kicking_the_a_ghosting_around_the_backbeat_and_opening_the_hat_before_it()
{
    let drums = drums_of(FUNK_GENRE, FUNK).expect(WRITES_THE_STYLE);
    let sixteenths = Grid::Sixteenths.steps_in_a_bar();
    for state in [State::Medium, State::Strong, State::Full] {
        let bar = &drums.bars[state.index()];
        assert_eq!(bar.cymbal_beats.len(), sixteenths, "{state:?}");
        let kick = struck(bar.kick);
        assert!(
            FUNK_KICK_AS.iter().all(|step| kick.contains(step)),
            "{state:?}: {kick:?}"
        );
    }
    for state in [State::Strong, State::Full] {
        let snare = struck(drums.bars[state.index()].backbeat_beats);
        assert!(
            FUNK_GHOSTS.iter().all(|step| snare.contains(step)),
            "{state:?}: {snare:?}"
        );
    }
    let full = &drums.bars[State::Full.index()];
    let pieces = full.pieces();
    let open = pieces.iter().find(|(drum, _)| *drum == Drum::OpenHat);
    assert_eq!(
        open.map(|(_, beats)| struck(beats)),
        Some(BEFORE_THE_BACKBEATS.to_vec())
    );
}

#[test]
fn the_slow_blues_rides_three_to_a_beat() {
    let drums = drums_of(BLUES, SLOW_BLUES).expect(WRITES_THE_STYLE);
    let triplets = Grid::Triplets.steps_in_a_bar();
    for state in [State::Medium, State::Strong, State::Full] {
        let cymbal = drums.bars[state.index()].cymbal_beats;
        assert_eq!(struck(cymbal).len(), triplets, "{state:?}");
    }
}

#[test]
fn the_second_lines_second_bar_adds_the_heavy_fourth_beat() {
    let drums = drums_of(FUNK_GENRE, NEW_ORLEANS).expect(WRITES_THE_STYLE);
    let kick = drums
        .second_bar
        .iter()
        .find(|(drum, _)| *drum == Drum::Kick);
    assert_eq!(kick.map(|(_, beats)| struck(beats)), Some(vec![BEAT_FOUR]));
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum grooves the drumming research corrected (WIZ-26.18), held where a style's identity rests on them: punk's
//! strong and full states play the two-beat, the kick on every beat and the snare on every and; the shuffles' kick
//! never drives every eighth; New Orleans's kick falls on one and three; and sixties soul's medium state keeps the
//! plain backbeat on two and four; and disco's open hat plays on every offbeat in every state.

use llamatron_names::genre_names::{
    BLUES, DISCO, FUNK_GENRE, NEW_ORLEANS, PUNK, ROCK, SHUFFLE, SIXTIES_SOUL, TEXAS_SHUFFLE,
};
use llamatron_wizard::band::State;
use llamatron_wizard::drums::{Drum, DrumStyle};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::subgenre::EIGHTHS_IN_A_BAR;
use llamatron_wizard::touch::Beats;

/// The eighths of a bar on a beat, and those between, as a beat's two halves.
const EIGHTHS_IN_A_BEAT: usize = 2;
/// The eighths of beats one and three.
const ONE_AND_THREE: [usize; 2] = [0, 4];
/// The eighths of two and four.
const TWO_AND_FOUR: [usize; 2] = [2, 6];

fn drums_of(genre: &str, subgenre: &str) -> Option<&'static DrumStyle> {
    presets_of(genre, subgenre).map(|style| &style.drums)
}

const WRITES_THE_STYLE: &str = "the wizard writes the style";

/// The eighths of a bar a figure strikes.
fn struck(beats: &Beats) -> Vec<usize> {
    (0..EIGHTHS_IN_A_BAR)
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
        assert_eq!(struck(&bar.kick), on_the_beats, "{state:?}");
        assert_eq!(struck(&bar.backbeat_beats), on_the_ands, "{state:?}");
    }
}

#[test]
fn a_shuffles_kick_never_drives_every_eighth() {
    for subgenre in [SHUFFLE, TEXAS_SHUFFLE] {
        for bar in &drums_of(BLUES, subgenre).expect(WRITES_THE_STYLE).bars {
            assert!(struck(&bar.kick).len() < EIGHTHS_IN_A_BAR, "{subgenre}");
        }
    }
}

#[test]
fn the_second_lines_kick_falls_on_one_and_three() {
    for bar in &drums_of(FUNK_GENRE, NEW_ORLEANS)
        .expect(WRITES_THE_STYLE)
        .bars
    {
        assert_eq!(struck(&bar.kick), ONE_AND_THREE.to_vec());
    }
}

#[test]
fn sixties_souls_medium_state_keeps_the_plain_backbeat() {
    let drums = drums_of(FUNK_GENRE, SIXTIES_SOUL).expect(WRITES_THE_STYLE);
    let bar = &drums.bars[State::Medium.index()];
    assert_eq!(struck(&bar.backbeat_beats), TWO_AND_FOUR.to_vec());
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

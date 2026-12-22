// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum grooves the drumming research corrected (WIZ-26.18), held where a style's identity rests on them: punk's
//! strong and full states play the two-beat, the kick on every beat and the snare on every and; the blues styles' kick
//! never drives every eighth; New Orleans's kick falls on one and three; and sixties soul's medium state keeps the
//! plain backbeat on two and four; and disco's open hat plays on every offbeat in every state. On the finer grid, funk
//! plays sixteenths, its kick on the "a" of one and of two, ghost notes on the "e" and the "a", and the hat opening
//! just before the backbeat; the slow blues's riding cymbal plays three to a beat; and New Orleans's second bar adds
//! the heavy fourth beat. From the drumming styles: disco's fullest state ghosts the odd sixteenths between two-handed
//! hats; punk's medium state is garage four on the floor; a ballad's kick stays the same from verse to chorus; orchestral
//! pop doubles its one backbeat with the clap and the tambourine; and sixties soul's four on the snare rings the
//! tambourine on every beat.

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::song::constants::genres::{
    BLUES, DISCO, FUNK, FUNK_GENRE, JUMP_BLUES, MINOR_BLUES, NEW_ORLEANS, ORCHESTRAL_POP, POP,
    PUNK, ROCK, ROCK_BALLAD, SIXTIES_SOUL, SLOW_BLUES, SOUL_BALLAD,
};
use llamatron_song_writing::band::Intensity;
use llamatron_song_writing::drums::{DrumBar, DrumStyle, KitPieceKind};
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::grid::RhythmGrid;
use llamatron_song_writing::subgenre::EIGHTHS_IN_A_BAR;
use llamatron_song_writing::touch::TouchBar;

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
/// The sixteenths of an eighth: every other sixteenth is odd.
const SIXTEENTHS_IN_AN_EIGHTH: usize = 2;

fn drums_of(genre: &str, subgenre: &str) -> Option<&'static DrumStyle> {
    presets_of(genre, subgenre).map(|style| &style.drums)
}

const WRITES_THE_STYLE: &str = "the wizard writes the style";

/// The steps of a bar a figure strikes, eighths or the grid's own steps as the bar is written.
fn struck(beats: TouchBar) -> Vec<usize> {
    (0..beats.len()).filter(|place| beats[*place].is_some()).collect()
}

#[test]
fn punks_strong_and_full_states_play_the_two_beat() {
    let drums = drums_of(ROCK, PUNK).expect(WRITES_THE_STYLE);
    let on_the_beats: Vec<usize> = (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    let on_the_ands: Vec<usize> = (1..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    for state in [Intensity::Strong, Intensity::Full] {
        let bar = &drums.bars[state.index()];
        assert_eq!(struck(bar.kick), on_the_beats, "{state:?}");
        assert_eq!(struck(bar.backbeat_beats), on_the_ands, "{state:?}");
    }
}

#[test]
fn a_blues_kick_never_drives_every_eighth() {
    for subgenre in [JUMP_BLUES, MINOR_BLUES, SLOW_BLUES] {
        for bar in &drums_of(BLUES, subgenre).expect(WRITES_THE_STYLE).bars {
            assert!(struck(bar.kick).len() < EIGHTHS_IN_A_BAR, "{subgenre}");
        }
    }
}

#[test]
fn the_second_lines_kick_falls_on_one_and_three() {
    for bar in &drums_of(FUNK_GENRE, NEW_ORLEANS).expect(WRITES_THE_STYLE).bars {
        assert_eq!(struck(bar.kick), ONE_AND_THREE.to_vec());
    }
}

#[test]
fn sixties_souls_medium_state_keeps_the_plain_backbeat() {
    let drums = drums_of(FUNK_GENRE, SIXTIES_SOUL).expect(WRITES_THE_STYLE);
    let bar = &drums.bars[Intensity::Medium.index()];
    assert_eq!(struck(bar.backbeat_beats), TWO_AND_FOUR.to_vec());
}

#[test]
fn discos_open_hat_plays_on_every_offbeat_in_every_state() {
    for bar in &drums_of(FUNK_GENRE, DISCO).expect(WRITES_THE_STYLE).bars {
        let pieces = bar.pieces();
        let Some((_, open_hat)) = pieces.iter().find(|(drum, _)| *drum == KitPieceKind::OpenHat)
        else {
            panic!("disco's open hat plays in every state");
        };
        let steps_in_an_eighth = open_hat.len() / EIGHTHS_IN_A_BAR;
        let on_the_ands: Vec<usize> = (1..EIGHTHS_IN_A_BAR)
            .step_by(EIGHTHS_IN_A_BEAT)
            .map(|eighth| eighth * steps_in_an_eighth)
            .collect();
        assert_eq!(struck(open_hat), on_the_ands);
    }
}

#[test]
fn funk_plays_sixteenths_kicking_the_a_ghosting_around_the_backbeat_and_opening_the_hat_before_it()
{
    let drums = drums_of(FUNK_GENRE, FUNK).expect(WRITES_THE_STYLE);
    let sixteenths = RhythmGrid::Sixteenths.steps_in_a_bar();
    for state in [Intensity::Medium, Intensity::Strong, Intensity::Full] {
        let bar = &drums.bars[state.index()];
        assert_eq!(bar.cymbal_beats.len(), sixteenths, "{state:?}");
        let kick = struck(bar.kick);
        assert!(FUNK_KICK_AS.iter().all(|step| kick.contains(step)), "{state:?}: {kick:?}");
    }
    for state in [Intensity::Strong, Intensity::Full] {
        let snare = struck(drums.bars[state.index()].backbeat_beats);
        assert!(FUNK_GHOSTS.iter().all(|step| snare.contains(step)), "{state:?}: {snare:?}");
    }
    let full = &drums.bars[Intensity::Full.index()];
    let pieces = full.pieces();
    let open = pieces.iter().find(|(drum, _)| *drum == KitPieceKind::OpenHat);
    assert_eq!(open.map(|(_, beats)| struck(beats)), Some(BEFORE_THE_BACKBEATS.to_vec()));
}

#[test]
fn the_slow_blues_rides_three_to_a_beat() {
    let drums = drums_of(BLUES, SLOW_BLUES).expect(WRITES_THE_STYLE);
    let triplets = RhythmGrid::Triplets.steps_in_a_bar();
    for state in [Intensity::Medium, Intensity::Strong, Intensity::Full] {
        let cymbal = drums.bars[state.index()].cymbal_beats;
        assert_eq!(struck(cymbal).len(), triplets, "{state:?}");
    }
}

#[test]
fn the_second_lines_second_bar_adds_the_heavy_fourth_beat() {
    let drums = drums_of(FUNK_GENRE, NEW_ORLEANS).expect(WRITES_THE_STYLE);
    let kick = drums.second_bar.iter().find(|(drum, _)| *drum == KitPieceKind::Kick);
    assert_eq!(kick.map(|(_, beats)| struck(beats)), Some(vec![BEAT_FOUR]));
}

/// The pieces a bar strikes on one drum, as the steps it strikes.
fn struck_on(bar: &DrumBar, drum: KitPieceKind) -> Vec<usize> {
    let pieces = bar.pieces();
    pieces
        .iter()
        .find(|(each, _)| *each == drum)
        .map(|(_, beats)| struck(beats))
        .unwrap_or_default()
}

#[test]
fn discos_fullest_state_ghosts_the_odd_sixteenths_between_two_handed_hats() {
    let drums = drums_of(FUNK_GENRE, DISCO).expect(WRITES_THE_STYLE);
    let full = &drums.bars[Intensity::Full.index()];
    let odd_sixteenths: Vec<usize> =
        (1..RhythmGrid::Sixteenths.steps_in_a_bar()).step_by(SIXTEENTHS_IN_AN_EIGHTH).collect();
    let snare = struck(full.backbeat_beats);
    assert!(odd_sixteenths.iter().all(|step| snare.contains(step)), "{snare:?}");
}

#[test]
fn punks_medium_state_is_garage_four_on_the_floor() {
    let drums = drums_of(ROCK, PUNK).expect(WRITES_THE_STYLE);
    let medium = &drums.bars[Intensity::Medium.index()];
    let on_the_beats: Vec<usize> = (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    assert_eq!(struck(medium.kick), on_the_beats);
    assert_eq!(struck(medium.backbeat_beats), TWO_AND_FOUR.to_vec());
}

#[test]
fn a_ballads_kick_stays_the_same_from_verse_to_chorus() {
    for subgenre in [(ROCK, ROCK_BALLAD), (FUNK_GENRE, SOUL_BALLAD)] {
        let drums = drums_of(subgenre.0, subgenre.1).expect(WRITES_THE_STYLE);
        let kicks: Vec<Vec<usize>> = drums.bars.iter().map(|bar| struck(bar.kick)).collect();
        assert!(kicks.windows(PAIR).all(|pair| pair[0] == pair[1]), "{}: {kicks:?}", subgenre.1);
    }
}

#[test]
fn orchestral_pop_doubles_its_one_backbeat_and_four_on_the_snare_rings_the_tambourine_every_beat() {
    let orchestral_pop = drums_of(POP, ORCHESTRAL_POP).expect(WRITES_THE_STYLE);
    let strong = &orchestral_pop.bars[Intensity::Strong.index()];
    assert_eq!(struck_on(strong, KitPieceKind::Clap), vec![BEAT_FOUR]);
    assert_eq!(struck_on(strong, KitPieceKind::Tambourine), vec![BEAT_FOUR]);
    let sixties_soul = drums_of(FUNK_GENRE, SIXTIES_SOUL).expect(WRITES_THE_STYLE);
    let every_beat: Vec<usize> = (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
    let strong = &sixties_soul.bars[Intensity::Strong.index()];
    assert_eq!(struck_on(strong, KitPieceKind::Snare), every_beat);
    assert_eq!(struck_on(strong, KitPieceKind::Tambourine), every_beat);
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's presets: one small style's tempos, keys, chord loops, kick bars and band, each list with its shares.
//! A subgenre has no variants inside it; two styles that differ are two subgenres (WIZ-56.6).

use llamatron_music_theory::numeral::Numeral;

use crate::shares::Shares;

/// The bars of a chord loop, a chord to a bar.
pub const LOOP_BARS: usize = 4;
/// The eighth notes of a bar in four, the grid of a kick bar and of every one-bar figure.
pub const EIGHTHS_IN_A_BAR: usize = 8;

/// A loop of chords, a chord to a bar.
pub type ChordLoop = [Numeral; LOOP_BARS];

/// The eighth notes of a bar a kick sounds on, in the verse and in the chorus.
pub struct KickBar {
    pub verse: [bool; EIGHTHS_IN_A_BAR],
    pub chorus: [bool; EIGHTHS_IN_A_BAR],
}

/// The slowest and fastest tempos of a style, in beats a minute.
pub struct TempoBand {
    pub slowest: i64,
    pub fastest: i64,
}

/// The General MIDI sounds of a band's melodic players, counted from 1 as the instrument's GM sound is.
pub struct Band {
    pub tune: i64,
    pub chord_player: i64,
    pub keys: i64,
    pub bass: i64,
}

/// One subgenre's presets.
pub struct Subgenre {
    pub genre: &'static str,
    pub name: &'static str,
    pub tempo: TempoBand,
    pub keys: Shares<&'static str>,
    pub verse_loops: Shares<ChordLoop>,
    pub chorus_loops: Shares<ChordLoop>,
    /// The chord a verse ends on, leading into a chorus that starts at home.
    pub approach_into_chorus: Numeral,
    pub kick_bars: Shares<KickBar>,
    pub band: Band,
}

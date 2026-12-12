// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The blues subgenres the song wizard writes, a file each, and the chords they share: the retired blues template's
//! twelve-bar progressions, a chord to a bar. Where the template splits the last two bars into two chords each, the
//! loop keeps the home chord in the eleventh bar and the turn's last chord, the five, in the twelfth. A twelve-bar
//! section is a chorus, as blues players count one time through the twelve bars.

pub(crate) mod driving_shuffle;
pub(crate) mod jump_blues;
pub(crate) mod minor_blues;
pub(crate) mod shuffle;
pub(crate) mod slow_blues;
pub(crate) mod texas_shuffle;

use llamatron_music_theory::numeral::{Numeral, I, II, IV, V, VI};

use crate::shares::{share, Weighted};
use crate::subgenre::ChordLoop;

/// The retired template's "twelve bar".
pub(crate) const TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, I];
/// The retired template's "twelve bar quick change": the four chord in the second bar.
pub(crate) const QUICK_CHANGE: ChordLoop = &[I, IV, I, I, IV, IV, I, I, V, IV, I, V];
/// The retired template's "twelve bar slow change": the home chord for four bars, the turn to the five at the end.
pub(crate) const SLOW_CHANGE: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];
/// The retired template's "twelve bar with two five": the six, the two and the five leading home.
pub(crate) const TWO_FIVE: ChordLoop = &[I, IV, I, I, IV, IV, I, VI, II, V, I, V];
/// The retired template's "minor twelve bar", each numeral the minor scale's own chord.
pub(crate) const MINOR_TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, VI, V, I, V];

/// A section that climbs toward a chorus where a person adds one: the four chord, then the five.
pub(crate) static PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

/// A bridge where a person adds one: the four chord, home, the four chord and the five.
pub(crate) static BRIDGE: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, I, I, IV, IV, V, V], 100.0)];

/// The chord a solo or the intro ends on, so that the next chorus arrives at home.
pub(crate) const APPROACH: Numeral = V;

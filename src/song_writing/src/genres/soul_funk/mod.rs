// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The soul and funk subgenres the song wizard writes, read from the retired soul and funk template, a file each, and
//! the chord loops several of them share. Where the template gives a progression no chorus of its own, the chorus
//! plays the progression itself.

pub(crate) mod disco;
pub(crate) mod funk;
pub(crate) mod new_orleans;
pub(crate) mod sixties_soul;
pub(crate) mod soul_ballad;
pub(crate) mod southern_soul;

use llamatron_music_theory::numeral::{I, II, III, IV, V, VI};

use crate::shares::{share, Weighted};
use crate::subgenre::ChordLoop;

/// The retired template's "two chord vamp".
pub(crate) const TWO_CHORD_VAMP: ChordLoop = &[I, IV, I, IV];
pub(crate) const TWO_CHORD_BRIDGE: ChordLoop = &[II, V, II, V];
/// The retired template's "three chord".
pub(crate) const THREE_CHORD: ChordLoop = &[I, IV, V, IV];
pub(crate) const THREE_CHORD_BRIDGE: ChordLoop = &[IV, IV, V, V];
/// The retired template's "doo-wop".
pub(crate) const DOO_WOP: ChordLoop = &[I, VI, IV, V];
pub(crate) const DOO_WOP_BRIDGE: ChordLoop = &[IV, IV, I, I, II, II, V, V];
/// The retired template's "stepping up".
pub(crate) const STEPPING_UP: ChordLoop = &[I, III, IV, V];
pub(crate) const STEPPING_UP_BRIDGE: ChordLoop = &[II, V, II, V];
/// The retired template's "circle".
pub(crate) const CIRCLE: ChordLoop = &[I, VI, II, V];
pub(crate) const CIRCLE_BRIDGE: ChordLoop = &[IV, IV, III, VI];
/// The retired template's "twelve bar", the turn back to the five chord in the last bar.
pub(crate) const TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];

/// A pre-chorus where a person adds one, since the template's forms have none: the four chord, then the five.
pub(crate) static PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

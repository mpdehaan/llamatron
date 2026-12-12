// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pop subgenres the song wizard writes, read from the retired sixties pop template, a file each, and the chord
//! loops several of them share, each named for the template's progression and the kind of section it serves.

pub(crate) mod baroque;
pub(crate) mod big_studio;
pub(crate) mod bubblegum;
pub(crate) mod folk_pop;
pub(crate) mod soul_pop;
pub(crate) mod sunshine;

use llamatron_music_theory::numeral::{FLAT_VII, I, II, III, IV, V, VI};

use crate::shares::{share, Weighted};
use crate::subgenre::ChordLoop;

/// The retired template's "doo-wop".
pub(crate) const DOO_WOP_VERSE: ChordLoop = &[I, VI, IV, V];
pub(crate) const DOO_WOP_CHORUS: ChordLoop = &[I, VI, II, V];
pub(crate) const DOO_WOP_BRIDGE: ChordLoop = &[IV, IV, I, I, II, II, V, V];
/// The retired template's "three chord".
pub(crate) const THREE_CHORD_VERSE: ChordLoop = &[I, IV, I, V];
pub(crate) const THREE_CHORD_CHORUS: ChordLoop = &[IV, V, I, I];
pub(crate) const THREE_CHORD_BRIDGE: ChordLoop = &[IV, IV, V, V];
/// The retired template's "circle".
pub(crate) const CIRCLE_VERSE: ChordLoop = &[I, VI, II, V];
pub(crate) const CIRCLE_CHORUS: ChordLoop = &[III, VI, II, V];
pub(crate) const CIRCLE_BRIDGE: ChordLoop = &[IV, IV, III, VI];
/// The retired template's "falling bass", eight bars.
pub(crate) const FALLING_BASS_VERSE: ChordLoop = &[I, V, VI, III, IV, I, II, V];
pub(crate) const FALLING_BASS_CHORUS: ChordLoop = &[IV, V, III, VI, II, V, I, I];
pub(crate) const FALLING_BASS_BRIDGE: ChordLoop = &[VI, II, V, I];
/// The retired template's "borrowed flat seven".
pub(crate) const FLAT_SEVEN_VERSE: ChordLoop = &[I, FLAT_VII, IV, I];
pub(crate) const FLAT_SEVEN_CHORUS: ChordLoop = &[I, IV, FLAT_VII, V];
pub(crate) const FLAT_SEVEN_BRIDGE: ChordLoop = &[VI, VI, II, V];
/// The retired template's "one and four".
pub(crate) const ONE_AND_FOUR_VERSE: ChordLoop = &[I, IV, I, IV];
pub(crate) const ONE_AND_FOUR_CHORUS: ChordLoop = &[IV, V, I, I];
pub(crate) const ONE_AND_FOUR_BRIDGE: ChordLoop = &[VI, VI, II, V];
/// The retired template's "stepping up".
pub(crate) const STEPPING_UP_VERSE: ChordLoop = &[I, III, IV, V];
pub(crate) const STEPPING_UP_CHORUS: ChordLoop = &[IV, V, I, VI];
pub(crate) const STEPPING_UP_BRIDGE: ChordLoop = &[II, V, II, V];

/// A pre-chorus where a person adds one, since the template's forms have none: the four chord or the two, then the
/// five.
pub(crate) static PRE_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[II, II, V, V], 40.0)];

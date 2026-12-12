// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bars of strokes that several subgenres' guitarists play over a held chord through an Accompaniment in guitar mode, an eighth each:
//! strums, palm mutes, chops, picked strings and scratches. A subgenre's file picks among these for each state of a
//! guitar. Every bar is a recipe, judgment until it is measured, except where its comment names the retired
//! template it is read from.

use llamatron_model::file::constants::file_format::StrokeWords;

use crate::band::StrokeBar;
use crate::subgenre::EIGHTHS_IN_A_BAR;

/// One strum on the first beat, left to ring through the bar.
pub(crate) const ONE_STRUM: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
];

/// A strum on one and on three, each ringing for half the bar.
pub(crate) const HALF_STRUMS: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
];

/// A downstroke on every beat.
pub(crate) const QUARTER_DOWNS: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
];

/// A downstroke on every eighth: the retired templates' "downstrokes".
pub(crate) const EIGHTH_DOWNS: StrokeBar = [StrokeWords::DOWN; EIGHTHS_IN_A_BAR];

/// Every eighth palm-muted but the first, which is struck open.
pub(crate) const PALM_MUTED: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
];

/// The strummed bar of the retired templates: down, a gap, down and up, a gap, up, down and up.
pub(crate) const FOLK_STRUM: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::UP,
];

/// Down on every beat and up on every and: the strum at its fullest.
pub(crate) const DOWN_UP_EIGHTHS: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::UP,
];

/// A chord struck on one and again on the and of two, held: the retired rock template's "held power chords".
pub(crate) const HELD_PUSH: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
];

/// An upstroke on the and of two and of four alone.
pub(crate) const OFFBEAT_UPS_HALF: StrokeBar = [
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::UP,
];

/// An upstroke on every and: the retired rock template's "clipped offbeats".
pub(crate) const OFFBEAT_UPS: StrokeBar = [
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::UP,
];

/// A short stab on every and.
pub(crate) const OFFBEAT_STABS: StrokeBar = [
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
];

/// A short chop on two and four: the retired templates' "chops on two and four", cut short.
pub(crate) const CHOPS_TWO_FOUR: StrokeBar = [
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
];

/// Chops on two and four, the second answered by one more on its and.
pub(crate) const CHOPS_WITH_PICKUP: StrokeBar = [
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::NOTHING,
    StrokeWords::STAB,
    StrokeWords::STAB,
];

/// The bass string then one higher string on each beat, picked.
pub(crate) const PICKED_HALVES: StrokeBar = [
    StrokeWords::BASS,
    StrokeWords::NOTHING,
    StrokeWords::STRING_3,
    StrokeWords::NOTHING,
    StrokeWords::STRING_2,
    StrokeWords::NOTHING,
    StrokeWords::STRING_1,
    StrokeWords::NOTHING,
];

/// The strings picked one an eighth, up the chord and back: the retired templates' "chiming arpeggio".
pub(crate) const ARPEGGIO_UP_DOWN: StrokeBar = [
    StrokeWords::BASS,
    StrokeWords::STRING_3,
    StrokeWords::STRING_2,
    StrokeWords::STRING_1,
    StrokeWords::STRING_2,
    StrokeWords::STRING_3,
    StrokeWords::STRING_2,
    StrokeWords::STRING_1,
];

/// A downstroke on each beat and a mute on each and: the shuffle's chug, played straight.
pub(crate) const BOOGIE_CHUG: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::DOWN,
    StrokeWords::MUTE,
];

/// A muted stroke on each beat and the chord sounded up on each and.
pub(crate) const MUTED_UPBEATS: StrokeBar = [
    StrokeWords::MUTE,
    StrokeWords::UP,
    StrokeWords::MUTE,
    StrokeWords::UP,
    StrokeWords::MUTE,
    StrokeWords::UP,
    StrokeWords::MUTE,
    StrokeWords::UP,
];

/// Most strokes muted scratches and a few let sound: the retired soul template's "scratch sixteenths", folded onto
/// eighths.
pub(crate) const SCRATCH: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::MUTE,
    StrokeWords::UP,
    StrokeWords::MUTE,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::MUTE,
];

/// Scratches on the ands alone, the chord sounding on one.
pub(crate) const SCRATCH_SPARSE: StrokeBar = [
    StrokeWords::DOWN,
    StrokeWords::MUTE,
    StrokeWords::NOTHING,
    StrokeWords::MUTE,
    StrokeWords::NOTHING,
    StrokeWords::MUTE,
    StrokeWords::NOTHING,
    StrokeWords::MUTE,
];

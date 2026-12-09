// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bars of strokes that several subgenres' guitarists play over a held chord through an Accompaniment in guitar mode, an eighth each:
//! strums, palm mutes, chops, picked strings and scratches. A subgenre's file picks among these for each state of a
//! guitar. Every bar is a recipe, judgment until it is measured, except where its comment names the retired
//! template it is read from.

use llamatron_model::file::constants::file_format::Stroke;

use crate::band::StrokeBar;
use crate::subgenre::EIGHTHS_IN_A_BAR;

/// One strum on the first beat, left to ring through the bar.
pub const ONE_STRUM: StrokeBar = [
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
];

/// A strum on one and on three, each ringing for half the bar.
pub const HALF_STRUMS: StrokeBar = [
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
];

/// A downstroke on every beat.
pub const QUARTER_DOWNS: StrokeBar = [
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::NOTHING,
];

/// A downstroke on every eighth: the retired templates' "downstrokes".
pub const EIGHTH_DOWNS: StrokeBar = [Stroke::DOWN; EIGHTHS_IN_A_BAR];

/// Every eighth palm-muted but the first, which is struck open.
pub const PALM_MUTED: StrokeBar = [
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::MUTE,
];

/// The strummed bar of the retired templates: down, a gap, down and up, a gap, up, down and up.
pub const FOLK_STRUM: StrokeBar = [
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::UP,
];

/// Down on every beat and up on every and: the strum at its fullest.
pub const DOWN_UP_EIGHTHS: StrokeBar = [
    Stroke::DOWN,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::UP,
];

/// A chord struck on one and again on the and of two, held: the retired rock template's "held power chords".
pub const HELD_PUSH: StrokeBar = [
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::DOWN,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
];

/// An upstroke on the and of two and of four alone.
pub const OFFBEAT_UPS_HALF: StrokeBar = [
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::UP,
];

/// An upstroke on every and: the retired rock template's "clipped offbeats".
pub const OFFBEAT_UPS: StrokeBar = [
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::UP,
    Stroke::NOTHING,
    Stroke::UP,
];

/// A short stab on every and.
pub const OFFBEAT_STABS: StrokeBar = [
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
    Stroke::STAB,
];

/// A short chop on two and four: the retired templates' "chops on two and four", cut short.
pub const CHOPS_TWO_FOUR: StrokeBar = [
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
];

/// Chops on two and four, the second answered by one more on its and.
pub const CHOPS_WITH_PICKUP: StrokeBar = [
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::NOTHING,
    Stroke::STAB,
    Stroke::STAB,
];

/// The bass string then one higher string on each beat, picked.
pub const PICKED_HALVES: StrokeBar = [
    Stroke::BASS,
    Stroke::NOTHING,
    Stroke::STRING_3,
    Stroke::NOTHING,
    Stroke::STRING_2,
    Stroke::NOTHING,
    Stroke::STRING_1,
    Stroke::NOTHING,
];

/// The strings picked one an eighth, up the chord and back: the retired templates' "chiming arpeggio".
pub const ARPEGGIO_UP_DOWN: StrokeBar = [
    Stroke::BASS,
    Stroke::STRING_3,
    Stroke::STRING_2,
    Stroke::STRING_1,
    Stroke::STRING_2,
    Stroke::STRING_3,
    Stroke::STRING_2,
    Stroke::STRING_1,
];

/// A downstroke on each beat and a mute on each and: the shuffle's chug, played straight.
pub const BOOGIE_CHUG: StrokeBar = [
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::DOWN,
    Stroke::MUTE,
];

/// A muted stroke on each beat and the chord sounded up on each and.
pub const MUTED_UPBEATS: StrokeBar = [
    Stroke::MUTE,
    Stroke::UP,
    Stroke::MUTE,
    Stroke::UP,
    Stroke::MUTE,
    Stroke::UP,
    Stroke::MUTE,
    Stroke::UP,
];

/// Most strokes muted scratches and a few let sound: the retired soul template's "scratch sixteenths", folded onto
/// eighths.
pub const SCRATCH: StrokeBar = [
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::MUTE,
    Stroke::UP,
    Stroke::MUTE,
    Stroke::UP,
    Stroke::DOWN,
    Stroke::MUTE,
];

/// Scratches on the ands alone, the chord sounding on one.
pub const SCRATCH_SPARSE: StrokeBar = [
    Stroke::DOWN,
    Stroke::MUTE,
    Stroke::NOTHING,
    Stroke::MUTE,
    Stroke::NOTHING,
    Stroke::MUTE,
    Stroke::NOTHING,
    Stroke::MUTE,
];

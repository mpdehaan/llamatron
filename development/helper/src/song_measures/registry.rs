// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The registry of the measures of a style's songs, by subject, in the order they are printed.

use super::band::BAND;
use super::contrast::CONTRAST;
use super::drums::DRUMS;
use super::growth::GROWTH;
use super::harmony::HARMONY;
use super::hook::HOOK;
use super::loudness::LOUDNESS;
use super::measure::MeasureGroup;
use super::moments::MOMENTS;
use super::phrases::PHRASES;
use super::signs::SIGNS;
use super::solos::SOLOS;
use super::variety::VARIETY;

/// The groups read in a song's notes.
pub(super) const NOTE_GROUPS: [&MeasureGroup; 11] = [
    &GROWTH, &MOMENTS, &HOOK, &PHRASES, &CONTRAST, &SOLOS, &BAND, &DRUMS, &HARMONY, &VARIETY,
    &SIGNS,
];
/// The groups read in a song's sound, for which it is played offline.
pub(super) const SOUND_GROUPS: [&MeasureGroup; 1] = [&LOUDNESS];

/// Every group.
pub(super) fn groups() -> impl Iterator<Item = &'static MeasureGroup> {
    NOTE_GROUPS.into_iter().chain(SOUND_GROUPS)
}

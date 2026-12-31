// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The modes of the Accompaniment generator that turn a clip's chords into a part under the tune: a guitar, fretted and
//! struck, and the figures that keyboard players and bands build from a chord.

mod clip_parts;
pub(crate) mod guitar;
#[cfg(test)]
mod guitar_tests;
pub(crate) mod keys_band;
#[cfg(test)]
mod testing;

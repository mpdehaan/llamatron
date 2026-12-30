// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections that the settings of a note, a row of a pattern's steps each, are grouped under, each with its tab in
//! the window of a note, whose name and icon its box under the notes has too.

use llamatron_core::editing::tab_name::TabName;

use crate::constants::tabs;

/// A section of a note's settings, in the order they are listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum RowSection {
    Chord,
    Velocity,
    Timing,
    Keyswitch,
    Ccs,
    Draws,
    Advanced,
}

impl RowSection {
    /// Every section, in the order they are listed.
    pub const ALL: [RowSection; 7] = [
        RowSection::Chord,
        RowSection::Velocity,
        RowSection::Timing,
        RowSection::Keyswitch,
        RowSection::Ccs,
        RowSection::Draws,
        RowSection::Advanced,
    ];

    /// The sections that have a box under the notes, which shows their settings for every step, a row each.
    pub const UNDER_NOTES: [RowSection; 6] = [
        RowSection::Velocity,
        RowSection::Timing,
        RowSection::Keyswitch,
        RowSection::Ccs,
        RowSection::Draws,
        RowSection::Advanced,
    ];

    /// The section's tab in the window of a note.
    pub fn tab(self) -> TabName {
        match self {
            RowSection::Chord => tabs::NOTE_CHORD,
            RowSection::Velocity => tabs::NOTE_VELOCITY,
            RowSection::Timing => tabs::NOTE_TIMING,
            RowSection::Keyswitch => tabs::NOTE_KEYSWITCH,
            RowSection::Ccs => tabs::NOTE_CCS,
            RowSection::Draws => tabs::NOTE_DRAWS,
            RowSection::Advanced => tabs::NOTE_ADVANCED,
        }
    }
}

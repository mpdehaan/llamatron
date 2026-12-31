// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections that the rows of a pattern's steps are grouped under, each with the name and the icon of the button
//! that opens its box under the notes.

use llamatron_core::editing::icon::Icon;
use llamatron_strings::labels;

/// A section of rows, in the order of the buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum RowSection {
    Velocity,
    Timing,
    Keyswitch,
    Ccs,
    DrawNotes,
    DrawVelocities,
    Advanced,
}

impl RowSection {
    pub const ALL: [RowSection; 7] = [
        RowSection::Velocity,
        RowSection::Timing,
        RowSection::Keyswitch,
        RowSection::Ccs,
        RowSection::DrawNotes,
        RowSection::DrawVelocities,
        RowSection::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RowSection::Velocity => labels::MSG_VELOCITY_SECTION_NAME,
            RowSection::Timing => labels::MSG_TIMING_SECTION_NAME,
            RowSection::Keyswitch => labels::MSG_KEYSWITCH_SECTION_NAME,
            RowSection::Ccs => labels::MSG_CCS_SECTION_NAME,
            RowSection::DrawNotes => labels::MSG_DRAW_NOTES_SECTION_NAME,
            RowSection::DrawVelocities => labels::MSG_DRAW_VELOCITIES_SECTION_NAME,
            RowSection::Advanced => labels::MSG_ADVANCED_SECTION_NAME,
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            RowSection::Velocity => Icon::Gauge,
            RowSection::Timing => Icon::Clock,
            RowSection::Keyswitch => Icon::Key,
            RowSection::Ccs => Icon::ChartLine,
            RowSection::DrawNotes | RowSection::DrawVelocities => Icon::Dice,
            RowSection::Advanced => Icon::Hand,
        }
    }
}

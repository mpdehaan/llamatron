// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of track, of the patterns a track of each type plays, and of the oscillators its built-in synth takes.

use llamatron_synthesis::synth::oscillators::Suitability;

/// Notes, one drum that a pattern's notes tune, or a kit of drums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackType {
    Normal,
    Drum,
    Kit,
}

impl TrackType {
    /// The type that a file's two settings name; a kit is a kit whatever its drum setting says.
    pub(crate) fn of(drum: bool, kit: bool) -> TrackType {
        if kit {
            TrackType::Kit
        } else if drum {
            TrackType::Drum
        } else {
            TrackType::Normal
        }
    }

    pub fn is_drum(self) -> bool {
        self != TrackType::Normal
    }

    /// The oscillator types its built-in synth takes: one drum's on a drum track, a kit's on a kit track, and any other
    /// on a normal track.
    pub fn takes(self) -> Suitability {
        match self {
            TrackType::Normal => Suitability::Any,
            TrackType::Drum => Suitability::Drum,
            TrackType::Kit => Suitability::Kit,
        }
    }
}

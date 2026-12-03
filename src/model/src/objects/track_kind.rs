// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of track, and of the patterns a track of each kind plays.

/// Notes, one drum that a pattern's notes tune, or a kit of drums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackKind {
    Normal,
    Drum,
    Kit,
}

impl TrackKind {
    /// The kind that a file's two settings name; a kit is a kit whatever its drum setting says.
    pub(crate) fn of(drum: bool, kit: bool) -> TrackKind {
        if kit {
            TrackKind::Kit
        } else if drum {
            TrackKind::Drum
        } else {
            TrackKind::Normal
        }
    }

    pub fn is_drum(self) -> bool {
        self != TrackKind::Normal
    }
}

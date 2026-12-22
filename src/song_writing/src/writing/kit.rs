// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum kit's pieces as the General MIDI kit places them, each a note a drum step holds: its name, its sharp where
//! it has one, and its octave as a set's file counts octaves, from 0 (the kick, C1 under Live's Octave labels and MIDI
//! note 36, is C in octave 3).

use llamatron_model::values::tables::note::NoteName;

use crate::drums::KitPieceKind;

/// A piece of the kit as a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KitPiece {
    pub(crate) name: &'static str,
    pub(crate) sharp: bool,
    pub(crate) octave: i64,
}

/// The octaves the kit's pieces fall in.
const LOW_OCTAVE: i64 = 3;
const HIGH_OCTAVE: i64 = 4;

const fn piece(name: &'static str, sharp: bool, octave: i64) -> KitPiece {
    KitPiece { name, sharp, octave }
}

pub(crate) const KICK: KitPiece = piece(NoteName::C, false, LOW_OCTAVE);
pub(crate) const SIDE_STICK: KitPiece = piece(NoteName::C, true, LOW_OCTAVE);
pub(crate) const SNARE: KitPiece = piece(NoteName::D, false, LOW_OCTAVE);
pub(crate) const CLAP: KitPiece = piece(NoteName::D, true, LOW_OCTAVE);
pub(crate) const CLOSED_HAT: KitPiece = piece(NoteName::F, true, LOW_OCTAVE);
pub(crate) const LOW_TOM: KitPiece = piece(NoteName::A, false, LOW_OCTAVE);
pub(crate) const OPEN_HAT: KitPiece = piece(NoteName::A, true, LOW_OCTAVE);
pub(crate) const PEDAL_HAT: KitPiece = piece(NoteName::G, true, LOW_OCTAVE);
pub(crate) const MIDDLE_TOM: KitPiece = piece(NoteName::B, false, LOW_OCTAVE);
pub(crate) const CRASH: KitPiece = piece(NoteName::C, true, HIGH_OCTAVE);
pub(crate) const HIGH_TOM: KitPiece = piece(NoteName::D, false, HIGH_OCTAVE);
pub(crate) const RIDE: KitPiece = piece(NoteName::D, true, HIGH_OCTAVE);
pub(crate) const TAMBOURINE: KitPiece = piece(NoteName::F, true, HIGH_OCTAVE);
pub(crate) const COWBELL: KitPiece = piece(NoteName::G, true, HIGH_OCTAVE);

impl KitPieceKind {
    /// The note the piece sounds.
    pub(crate) fn piece(self) -> KitPiece {
        match self {
            KitPieceKind::Kick => KICK,
            KitPieceKind::Snare => SNARE,
            KitPieceKind::SideStick => SIDE_STICK,
            KitPieceKind::Clap => CLAP,
            KitPieceKind::ClosedHat => CLOSED_HAT,
            KitPieceKind::OpenHat => OPEN_HAT,
            KitPieceKind::PedalHat => PEDAL_HAT,
            KitPieceKind::Ride => RIDE,
            KitPieceKind::Crash => CRASH,
            KitPieceKind::HighTom => HIGH_TOM,
            KitPieceKind::MiddleTom => MIDDLE_TOM,
            KitPieceKind::LowTom => LOW_TOM,
            KitPieceKind::Tambourine => TAMBOURINE,
            KitPieceKind::Cowbell => COWBELL,
        }
    }
}

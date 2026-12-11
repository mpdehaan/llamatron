// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum kit's pieces as the General MIDI kit places them, each a note a drum step holds: its name, its sharp where
//! it has one, and its octave, as llamatron counts octaves (the kick is C3, key 36).

use llamatron_model::values::tables::note::NoteName;

use crate::drums::KitPieceKind;

/// A piece of the kit as a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitPiece {
    pub name: &'static str,
    pub sharp: bool,
    pub octave: i64,
}

/// The octaves the kit's pieces fall in.
const LOW_OCTAVE: i64 = 3;
const HIGH_OCTAVE: i64 = 4;

const fn piece(name: &'static str, sharp: bool, octave: i64) -> KitPiece {
    KitPiece { name, sharp, octave }
}

pub const KICK: KitPiece = piece(NoteName::C, false, LOW_OCTAVE);
pub const SIDE_STICK: KitPiece = piece(NoteName::C, true, LOW_OCTAVE);
pub const SNARE: KitPiece = piece(NoteName::D, false, LOW_OCTAVE);
pub const CLAP: KitPiece = piece(NoteName::D, true, LOW_OCTAVE);
pub const CLOSED_HAT: KitPiece = piece(NoteName::F, true, LOW_OCTAVE);
pub const LOW_TOM: KitPiece = piece(NoteName::A, false, LOW_OCTAVE);
pub const OPEN_HAT: KitPiece = piece(NoteName::A, true, LOW_OCTAVE);
pub const PEDAL_HAT: KitPiece = piece(NoteName::G, true, LOW_OCTAVE);
pub const MIDDLE_TOM: KitPiece = piece(NoteName::B, false, LOW_OCTAVE);
pub const CRASH: KitPiece = piece(NoteName::C, true, HIGH_OCTAVE);
pub const HIGH_TOM: KitPiece = piece(NoteName::D, false, HIGH_OCTAVE);
pub const RIDE: KitPiece = piece(NoteName::D, true, HIGH_OCTAVE);
pub const TAMBOURINE: KitPiece = piece(NoteName::F, true, HIGH_OCTAVE);
pub const COWBELL: KitPiece = piece(NoteName::G, true, HIGH_OCTAVE);

impl KitPieceKind {
    /// The note the piece sounds.
    pub fn piece(self) -> KitPiece {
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

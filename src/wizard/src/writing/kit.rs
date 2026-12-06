// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum kit's pieces as the General MIDI kit places them, each a note a drum step holds: its name, its sharp where
//! it has one, and its octave, as llamatron counts octaves (the kick is C3, key 36).

use llamatron_model::values::tables::note::NoteName;

/// A piece of the kit as a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitPiece {
    pub name: &'static str,
    pub sharp: bool,
    pub octave: i64,
}

pub const KICK: KitPiece = KitPiece {
    name: NoteName::C,
    sharp: false,
    octave: 3,
};
pub const SNARE: KitPiece = KitPiece {
    name: NoteName::D,
    sharp: false,
    octave: 3,
};
pub const CLOSED_HAT: KitPiece = KitPiece {
    name: NoteName::F,
    sharp: true,
    octave: 3,
};
pub const HIGH_TOM: KitPiece = KitPiece {
    name: NoteName::D,
    sharp: false,
    octave: 4,
};
pub const MIDDLE_TOM: KitPiece = KitPiece {
    name: NoteName::B,
    sharp: false,
    octave: 3,
};
pub const LOW_TOM: KitPiece = KitPiece {
    name: NoteName::A,
    sharp: false,
    octave: 3,
};
pub const CRASH: KitPiece = KitPiece {
    name: NoteName::C,
    sharp: true,
    octave: 4,
};

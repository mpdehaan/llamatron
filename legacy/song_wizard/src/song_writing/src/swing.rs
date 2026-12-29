// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much a subgenre's songs swing (WIZ-26.31, after the drumming styles): straight, or each pair of sixteenths or of
//! eighths played long and short, the second of the pair starting at a percentage of the pair, 50 being straight; funk
//! at 54 in sixteenths, the second line at 58 and early rock and roll at 56 in eighths. A song swings through a groove
//! of the set, named as the factory grooves are, the factory's own used where one has the name.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::objects::groove::Groove;
use llamatron_strings::{labels, song_wizard};

/// How much a subgenre's songs swing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Swing {
    Straight,
    Sixteenths(i64),
    Eighths(i64),
}

/// The swings a person picks among, and every swing a subgenre plays: straight, then each pair of eighths and of
/// sixteenths at the amounts the drumming styles give, each by the name a person sees, its groove's name.
impl ClosedSet for Swing {
    const ALL: &'static [Swing] = &[
        Swing::Straight,
        Swing::Eighths(54),
        Swing::Eighths(56),
        Swing::Eighths(58),
        Swing::Eighths(66),
        Swing::Sixteenths(54),
        Swing::Sixteenths(56),
        Swing::Sixteenths(58),
        Swing::Sixteenths(62),
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_STRAIGHT,
        song_wizard::MSG_WIZARD_EIGHTH_SWING_54,
        song_wizard::MSG_WIZARD_EIGHTH_SWING_56,
        song_wizard::MSG_WIZARD_EIGHTH_SWING_58,
        song_wizard::MSG_WIZARD_EIGHTH_SWING_66,
        song_wizard::MSG_WIZARD_SIXTEENTH_SWING_54,
        song_wizard::MSG_WIZARD_SIXTEENTH_SWING_56,
        song_wizard::MSG_WIZARD_SIXTEENTH_SWING_58,
        song_wizard::MSG_WIZARD_SIXTEENTH_SWING_62,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The percentage of a pair a straight second note starts at, and how far a groove's cell moves per point of swing:
/// the second cell of the pair moves by twice the swing over straight, as a share of its cell.
const STRAIGHT: i64 = 50;
const CELL_SHARE_PER_POINT: i64 = 2;
/// The notes a whole note holds of a sixteenth and of an eighth swing's cells.
const SIXTEENTHS: i128 = 16;
const EIGHTHS: i128 = 8;

impl Swing {
    /// The groove that plays the swing: a pair of cells, the second moved late.
    pub(crate) fn groove(self) -> Result<Option<Groove>, ValueError> {
        let (percent, cells_a_whole_note) = match self {
            Swing::Straight => return Ok(None),
            Swing::Sixteenths(percent) => (percent, SIXTEENTHS),
            Swing::Eighths(percent) => (percent, EIGHTHS),
        };
        let late = (percent - STRAIGHT) * CELL_SHARE_PER_POINT;
        Groove::of_cells(&[0, late], Rational::new(1, cells_a_whole_note)).map(Some)
    }
}

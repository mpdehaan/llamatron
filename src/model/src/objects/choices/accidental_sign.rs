// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sharp or a flat, and the mark it is shown by.

use llamatron_strings::marks;

use crate::file::constants::file_format::Accidental;
use crate::objects::named_choice::NamedChoice;

/// A sharp or a flat written on a step's degree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccidentalSign {
    Sharp,
    Flat,
}

impl NamedChoice for AccidentalSign {
    fn every() -> &'static [AccidentalSign] {
        &[AccidentalSign::Sharp, AccidentalSign::Flat]
    }

    fn word(self) -> &'static str {
        match self {
            AccidentalSign::Sharp => Accidental::SHARP,
            AccidentalSign::Flat => Accidental::FLAT,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            AccidentalSign::Sharp => marks::MSG_SHARP_MARK,
            AccidentalSign::Flat => marks::MSG_FLAT_MARK,
        }
    }
}

/// The mark of an accidental's word, or nothing for none or a word no accidental has.
pub fn accidental_mark(accidental: Option<&str>) -> &'static str {
    let sign = accidental.and_then(AccidentalSign::named);
    sign.map_or("", AccidentalSign::shown_name)
}

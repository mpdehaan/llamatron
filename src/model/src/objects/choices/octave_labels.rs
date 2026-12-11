// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the set numbers its octaves.

use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

/// How the set numbers its octaves, by where middle C falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctaveLabels {
    Live,
    Llamatron,
}

impl NamedChoice for OctaveLabels {
    fn every() -> &'static [OctaveLabels] {
        &[OctaveLabels::Live, OctaveLabels::Llamatron]
    }

    fn word(self) -> &'static str {
        match self {
            OctaveLabels::Live => file_format::OctaveLabelsWords::LIVE,
            OctaveLabels::Llamatron => file_format::OctaveLabelsWords::LLAMATRON,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            OctaveLabels::Live => labels::MSG_LIVE_OCTAVES,
            OctaveLabels::Llamatron => labels::MSG_LLAMATRON_OCTAVES,
        }
    }
}

/// How many octaves lower the Live numbering names an octave than llamatron's own numbering does.
const LIVE_OCTAVE_OFFSET: i64 = 2;

impl OctaveLabels {
    /// How many octaves lower this numbering names an octave than llamatron's own numbering does.
    pub fn octave_offset(self) -> i64 {
        match self {
            OctaveLabels::Live => LIVE_OCTAVE_OFFSET,
            OctaveLabels::Llamatron => 0,
        }
    }
}

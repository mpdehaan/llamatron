// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the set numbers its octaves.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::{OctaveLabelsWords, LIVE_OCTAVE_OFFSET};

/// How the set numbers its octaves, by where middle C falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctaveLabels {
    Live,
    Llamatron,
}

impl ClosedSet for OctaveLabels {
    const ALL: &'static [OctaveLabels] = &[OctaveLabels::Live, OctaveLabels::Llamatron];
    const WORDS: &'static [&'static str] = &[OctaveLabelsWords::LIVE, OctaveLabelsWords::LLAMATRON];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each numbering's word and the name a page shows it by.
pub(crate) static OCTAVE_LABELS_NAMES: &[(&str, &str)] = &[
    (OctaveLabelsWords::LIVE, labels::MSG_LIVE_OCTAVES),
    (OctaveLabelsWords::LLAMATRON, labels::MSG_LLAMATRON_OCTAVES),
];

impl OctaveLabels {
    /// How many octaves lower this numbering names an octave than llamatron's own numbering does.
    pub fn octave_offset(self) -> i64 {
        match self {
            OctaveLabels::Live => LIVE_OCTAVE_OFFSET,
            OctaveLabels::Llamatron => 0,
        }
    }
}

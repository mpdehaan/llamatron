// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which notes of a chord a step plays again an octave away.

use llamatron_strings::{labels, messages};

use crate::file::constants::file_format::DoublingWords;
use crate::objects::named_choice::NamedChoice;

/// Which notes of a chord a step plays again an octave away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteDoubling {
    LowUp,
    AllUp,
    AllDown,
    TopDown,
}

impl NamedChoice for NoteDoubling {
    fn every() -> &'static [NoteDoubling] {
        &[NoteDoubling::LowUp, NoteDoubling::AllUp, NoteDoubling::AllDown, NoteDoubling::TopDown]
    }

    fn word(self) -> &'static str {
        match self {
            NoteDoubling::LowUp => DoublingWords::LOW_UP,
            NoteDoubling::AllUp => DoublingWords::ALL_UP,
            NoteDoubling::AllDown => DoublingWords::ALL_DOWN,
            NoteDoubling::TopDown => DoublingWords::TOP_DOWN,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            NoteDoubling::LowUp => labels::MSG_LOW_UP_DOUBLING,
            NoteDoubling::AllUp => labels::MSG_ALL_UP_DOUBLING,
            NoteDoubling::AllDown => labels::MSG_ALL_DOWN_DOUBLING,
            NoteDoubling::TopDown => labels::MSG_TOP_DOWN_DOUBLING,
        }
    }
}

impl NoteDoubling {
    /// What the doubling plays, as a sentence about the chord says it.
    pub fn said(self) -> &'static str {
        match self {
            NoteDoubling::LowUp => messages::MSG_LOW_UP_DOUBLING_SAID,
            NoteDoubling::AllUp => messages::MSG_ALL_UP_DOUBLING_SAID,
            NoteDoubling::AllDown => messages::MSG_ALL_DOWN_DOUBLING_SAID,
            NoteDoubling::TopDown => messages::MSG_TOP_DOWN_DOUBLING_SAID,
        }
    }
}

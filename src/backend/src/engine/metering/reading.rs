// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a meter reads of an instrument's output: its spectrum, its newest note, and the levels of its audio input.

use llamatron_synthesis::pictures::movement::NoteOnPictures;

use super::input_level::InputLevels;
use super::spectrum::SpectrumReading;

/// The spectrum of what an instrument plays; its newest note as its voice plays it, none where none sounds, or where
/// the instrument is no built-in one; and the levels of the audio input it is heard through, silent where it has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutputReading {
    pub spectrum: SpectrumReading,
    pub note: Option<NoteOnPictures>,
    pub input: InputLevels,
}

impl OutputReading {
    /// Whether it is heard now, or its audio input has sound that is not heard, as a muted track's.
    pub fn is_sounding(&self) -> bool {
        self.spectrum.is_sounding || self.input != InputLevels::SILENT
    }
}

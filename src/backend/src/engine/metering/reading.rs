// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a meter reads of an instrument's output: its spectrum, and its newest note.

use llamatron_synthesis::pictures::movement::NoteOnPictures;

use super::spectrum::SpectrumReading;

/// The spectrum of what an instrument plays, and its newest note as its voice plays it; no note where none sounds, or
/// where the instrument is no built-in one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutputReading {
    pub spectrum: SpectrumReading,
    pub note: Option<NoteOnPictures>,
}

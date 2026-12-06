// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Chords";
pub const MSG_CAPTION_WORD: &str = generator_names::CHORDS;
pub const MSG_CHANGED_WORD: &str = "Chords";
pub const MSG_AUTO_CHORD_MODE: &str = "AutoChord";
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[("from_scale", "From scale"), ("major", "Major"), ("minor", "Minor"), ("augmented", "Augmented"), ("diminished", "Diminished"), ("power", "Power")];
pub const MSG_TAB_LABEL: &str = "Chords";

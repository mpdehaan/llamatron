// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Phrasing";
pub const MSG_KIND_WORD: &str = generator_names::PHRASING;
pub const MSG_CAPTION_WORD: &str = generator_names::PHRASING;
pub const MSG_CHANGED_WORD: &str = "Phrasing";
pub const MSG_LINE_LABEL: &str = "Line";
pub static MSG_LINE_NAMES: &[(i64, &str)] = &[(1, "1 bar"), (2, "2 bars"), (4, "4 bars")];
pub const MSG_BREATH_LABEL: &str = "Breath";
pub const MSG_RISE_LABEL: &str = "Rise and fall";
pub const MSG_NOTES_LABEL: &str = "Notes";
pub const HELP_PAGE: &str = "\nPlays a tune as a singer would deliver it, in lines. The pattern stays as written, and no note is left out.\nLine: how long a line of the tune is, a sentence of it.\nBreath: the silence after each line, taken from the line's last note: none, quick or deep.\nRise and fall: each line grows louder toward its main note, a long note late in the line, and falls away.\nNotes: choppy, each note short with space after; as written; or flowing, each note held until the next.\n";
pub const MSG_TAB_LABEL: &str = "Phrasing";

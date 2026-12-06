// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's form: the one form the first step of the wizard writes, intro, verse, chorus, verse, chorus, chorus,
//! ending, each with its length in bars (WIZ-1.9). The first verse is twice as long, so that the first chorus comes
//! after it has been set up; the last chorus is doubled.

use crate::chart::Part;

/// Each section of the form, in order, with its length in bars.
pub static FORM: [(Part, usize); 7] = [
    (Part::Intro, 4),
    (Part::Verse, 16),
    (Part::Chorus, 8),
    (Part::Verse, 8),
    (Part::Chorus, 8),
    (Part::Chorus, 8),
    (Part::Ending, 2),
];

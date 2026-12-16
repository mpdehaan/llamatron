// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the music theory notes state as rules a program runs: chords as Roman numerals in a key, and the pull of a
//! change from one chord to the next; and how long a length lasts at a tempo. The crate knows nothing of the song wizard, which reads it.

pub mod constants;
pub mod hook_measures;
pub mod numeral;
pub mod tempo;
pub mod tune;

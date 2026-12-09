// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The units every crate reckons in, each defined once: the half steps of an octave, a hundred percent, and the
//! parts of time. A crate that reckons in another number type derives its own once from these.

/// The half steps of an octave, which are also the twelve pitch classes.
pub const HALF_STEPS_PER_OCTAVE: i64 = 12;
pub const QUARTERS_A_WHOLE_NOTE: i64 = 4;

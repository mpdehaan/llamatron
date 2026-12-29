// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value that only the model's objects have: an exact number, a step's length, a length in its
//! setting's unit, an octave, and a value that one of the model's own checks passes, such as a scale's name.

pub mod checked;
pub(crate) mod exact;
pub mod length;
pub(crate) mod octave;
pub(crate) mod step_length;

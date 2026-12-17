// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value only the model's objects hold: an exact number, a step's length, a length in its
//! setting's unit, and a value held to one of the model's own checks, such as a scale's name.

pub mod checked;
pub(crate) mod exact;
pub mod length;
pub(crate) mod step_length;

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a setting's value only the model's objects hold: an exact number, a step's length, an instrument's
//! keyswitch map, and a value held to one of the model's own checks, such as a scale's name or a shape's length.

pub mod checked;
pub(crate) mod exact;
pub(crate) mod keyswitch_slots;
pub(crate) mod step_length;
pub(crate) mod written_length;

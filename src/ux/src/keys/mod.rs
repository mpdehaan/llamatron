// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys: their names, what a key from the page is called by the tracker's key tables, the keys actions are
//! pressed with, and which action a key does where the person is.

pub mod chords;
pub mod constants;
pub mod key_names;
pub mod resolver;

#[cfg(test)]
mod tests;

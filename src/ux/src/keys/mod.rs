// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys: their names, what a key from the page is called by the tracker's key tables, and the keys actions are
//! pressed with; which action a key does is the table of actions' (`actions::action_for`).

pub mod chords;
pub mod constants;
pub mod key_names;

#[cfg(test)]
mod tests;

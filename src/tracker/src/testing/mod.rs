// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What checks the tracker as a person uses it: the walk of every key on every page, the layout checks and the page tests' screen reader.

pub mod layout_checks;
#[cfg(test)]
pub(crate) mod scenarios;
#[cfg(test)]
pub(crate) mod screen_reader;
pub mod tour;

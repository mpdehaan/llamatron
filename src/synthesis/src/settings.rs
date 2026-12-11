// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every part's data starts with, before its settings.

use llamatron_core::data::Data;

/// What a part's data starts with, before its settings: its type's word.
pub fn part_heading(kind: &'static str) -> Vec<(&'static str, Data)> {
    vec![(crate::constants::spec::TYPE, Data::text(kind))]
}

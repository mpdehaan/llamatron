// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Mod Matrix route's sources: one that is a MIDI CC, and those a route reads but never scales another by.

use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::spec;

/// A Mod Matrix source that is a MIDI CC is `cc` and its number; the picker's entry that asks for one; the CC it asks
/// with first, the filter's cutoff by custom, and the highest CC.
pub(in crate::pages::set::instrument) const CONTROL_PREFIX: &str = spec::CC;

pub(in crate::pages::set::instrument) const DEFAULT_CC: i64 = 74;

/// The CC number a Mod Matrix source names, such as 74 for `cc74`, or None for any other source.
pub(in crate::pages::set::instrument) fn control_number(source: &str) -> Option<i64> {
    source
        .strip_prefix(CONTROL_PREFIX)?
        .parse::<i64>()
        .ok()
        .filter(|number| (0..=MAX_CC_NUMBER).contains(number))
}

/// The sources a route may read but never scale another by.
pub(in crate::pages::set::instrument) const SOURCES_ONLY: [&str; 1] = [spec::RANDOM];

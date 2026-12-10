// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's MIDI CC sources, and the sources that cannot be a Via.

use llamatron_midi::MAX_CC_NUMBER;
use llamatron_synthesis::constants::spec;

pub(in crate::pages::set::instrument) const CONTROL_PREFIX: &str = spec::CC;

pub(in crate::pages::set::instrument) const DEFAULT_CC: i64 = 74;

pub(in crate::pages::set::instrument) fn control_number(source: &str) -> Option<i64> {
    source
        .strip_prefix(CONTROL_PREFIX)?
        .parse::<i64>()
        .ok()
        .filter(|number| (0..=MAX_CC_NUMBER).contains(number))
}

pub(in crate::pages::set::instrument) const SOURCES_ONLY: [&str; 1] = [spec::RANDOM];

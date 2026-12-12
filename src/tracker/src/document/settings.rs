// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the set's settings, with their defaults.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::rational::Rational;
use llamatron_model::objects::choices::visualizer::VISUALIZER_NAMES;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::{self, Setlist};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::template::shortest_float;
use llamatron_strings::utils::pairs::lookup;

pub(crate) fn shown_octave(setlist: &Setlist, octave: i64) -> i64 {
    octave - setlist.get(&setlist::OCTAVE_LABELS).octave_offset()
}

pub fn mode_name(name: &str) -> String {
    named_in(VISUALIZER_NAMES, name)
}

pub(crate) fn named_in(names: &[(&str, &str)], value: &str) -> String {
    lookup(names, &value).copied().unwrap_or(value).to_string()
}

/// An exact number as a page shows it: a whole number plainly, else its shortest decimal.
pub(crate) fn exact_text(value: Rational) -> String {
    if value.is_whole() {
        return value.numerator().to_string();
    }
    shortest_float(value.to_float())
}

pub(crate) fn sorted_names(names: &[String]) -> Vec<String> {
    let mut sorted = names.to_vec();
    sorted.sort_by_key(|name| name_order(name));
    sorted
}

pub(crate) fn drums_from(setlist: &Setlist) -> i64 {
    setlist.get(&setlist::DEFAULT_DRUM_OCTAVE) * HALF_STEPS_PER_OCTAVE
}

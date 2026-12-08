// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the set's settings, with their defaults.

use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::choices::octave_labels::OctaveLabels;
use llamatron_model::objects::choices::visualizer::Visualizer;
use llamatron_model::objects::named_choice::{shown_name_of, NamedChoice};
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::pairs::lookup;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::fill::shortest_float;

pub fn shown_octave(setlist: &Setlist, octave: i64) -> i64 {
    let labels = setlist.octave_labels();
    let numbering = OctaveLabels::named(&labels);
    octave - numbering.map_or(0, OctaveLabels::octave_offset)
}

pub fn mode_name(name: &str) -> String {
    let shown = shown_name_of::<Visualizer>(name);
    shown.unwrap_or(name).to_string()
}

pub fn named_in(names: &[(&str, &str)], value: &str) -> String {
    lookup(names, &value).copied().unwrap_or(value).to_string()
}

pub fn number_text(value: &Data) -> String {
    llamatron_model::schema::validation::number(value).map_or(String::new(), exact_text)
}

/// An exact number as a page shows it: a whole number plainly, else its shortest decimal.
pub fn exact_text(value: Rational) -> String {
    if value.is_whole() {
        return value.numerator().to_string();
    }
    shortest_float(value.to_float())
}

pub fn sorted_names(names: &[String]) -> Vec<String> {
    let mut sorted = names.to_vec();
    sorted.sort_by_key(|name| name_order(name));
    sorted
}

pub fn drums_from(setlist: &Setlist) -> i64 {
    setlist.default_drum_octave() * HALF_STEPS_PER_OCTAVE
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the set's settings, with their defaults.

use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::OCTAVE_LABEL_OFFSETS;
use llamatron_names::pairs::{lookup, put};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::fill::shortest_float;

use crate::tables::choices::visualizers::VISUALIZER_MODE_NAMES;

pub fn with_inner_setting(
    groups: Option<&Data>,
    group: &str,
    setting: &str,
    value: Option<Data>,
) -> Option<Data> {
    let mut groups: Vec<(Data, Data)> = groups
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    let group = Data::text(group);
    let setting = Data::text(setting);
    let mut settings: Vec<(Data, Data)> = lookup(&groups, &group)
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    settings.retain(|(found, _)| *found != setting);
    settings.extend(value.map(|value| (setting, value)));
    put(&mut groups, group, Data::Map(settings));
    groups.retain(|(_, inner)| inner.as_map().is_some_and(|pairs| !pairs.is_empty()));
    (!groups.is_empty()).then_some(Data::Map(groups))
}

pub fn shown_octave(setlist: &Setlist, octave: i64) -> i64 {
    let labels = setlist.octave_labels();
    octave - lookup(OCTAVE_LABEL_OFFSETS, &labels).copied().unwrap_or(0)
}

pub fn mode_name(name: &str) -> String {
    lookup(VISUALIZER_MODE_NAMES, &name)
        .copied()
        .unwrap_or(name)
        .to_string()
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

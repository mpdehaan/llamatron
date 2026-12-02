// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's own settings as the pages read them, each with its default where the file leaves it out.

use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::defaults;
use llamatron_names::file_format::{SetlistSetting, OCTAVE_LABEL_OFFSETS, VISUALIZER_NAMES};
use llamatron_names::pairs::{lookup, put};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::fill::shortest_float;

use crate::tables::choices::visualizers::VISUALIZER_MODE_NAMES;

/// Groups of settings, such as a track's built-in generators by their kinds, with one setting of one group written, or
/// taken out with None; None where no group is left.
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

pub fn text_of(setlist: &Setlist, name: &str) -> String {
    setlist
        .stored_value(name)
        .and_then(Data::as_str)
        .unwrap_or("")
        .to_string()
}

pub fn bool_of(setlist: &Setlist, name: &str, default: bool) -> bool {
    match setlist.stored_value(name) {
        Some(Data::Bool(value)) => *value,
        _ => default,
    }
}

pub fn whole_of(setlist: &Setlist, name: &str, default: i64) -> i64 {
    setlist
        .stored_value(name)
        .and_then(Data::as_i64)
        .unwrap_or(default)
}

pub fn choice_of(setlist: &Setlist, name: &str, default: &str) -> String {
    setlist
        .stored_value(name)
        .and_then(Data::as_str)
        .unwrap_or(default)
        .to_string()
}

pub fn octave_labels(setlist: &Setlist) -> String {
    choice_of(
        setlist,
        SetlistSetting::OCTAVE_LABELS,
        defaults::DEFAULT_OCTAVE_LABELS,
    )
}

/// An octave as the set's octave labels show it: two lower with Live's.
pub fn shown_octave(setlist: &Setlist, octave: i64) -> i64 {
    let labels = octave_labels(setlist);
    octave - lookup(OCTAVE_LABEL_OFFSETS, &labels).copied().unwrap_or(0)
}

/// The modes the visualizer key leaves out, in the modes' order.
pub fn hidden_visualizers(setlist: &Setlist) -> Vec<String> {
    let hidden: Vec<String> = setlist
        .stored_value(SetlistSetting::HIDDEN_VISUALIZERS)
        .and_then(Data::as_list)
        .unwrap_or(&[])
        .iter()
        .filter_map(|name| name.as_str().map(str::to_string))
        .collect();
    VISUALIZER_NAMES
        .iter()
        .filter(|name| hidden.iter().any(|each| each == *name))
        .map(|name| name.to_string())
        .collect()
}

/// A visualizer mode's name on screen.
pub fn mode_name(name: &str) -> String {
    lookup(VISUALIZER_MODE_NAMES, &name)
        .copied()
        .unwrap_or(name)
        .to_string()
}

/// A name of a fixed list's words, by its value.
pub fn named_in(names: &[(&str, &str)], value: &str) -> String {
    lookup(names, &value).copied().unwrap_or(value).to_string()
}

/// An exact number as text: a whole number as one, and otherwise as a decimal, as a tempo is shown.
pub fn number_text(value: &Data) -> String {
    match llamatron_model::schema::validation::number(value) {
        Ok(rational) if rational.denominator() == 1 => rational.numerator().to_string(),
        Ok(rational) => shortest_float(rational.to_float()),
        Err(_) => String::new(),
    }
}

/// Names in the order a picker shows them: by name ignoring case, a number at a name's end read as a number.
pub fn sorted_names(names: &[String]) -> Vec<String> {
    let mut sorted = names.to_vec();
    sorted.sort_by_key(|name| name_order(name));
    sorted
}

/// A song's own setting, or None where the file leaves it out.
pub fn song_text(song: &Song, name: &str) -> Option<String> {
    song.stored_value(name)
        .and_then(Data::as_str)
        .map(str::to_string)
}

/// The first note of the drums' octave, the set's Default drum octave's lowest note, which a built-in drum kit is tuned
/// from.
pub fn drums_from(setlist: &Setlist) -> i64 {
    let octave = whole_of(
        setlist,
        SetlistSetting::DEFAULT_DRUM_OCTAVE,
        defaults::DEFAULT_DRUM_OCTAVE,
    );
    octave * HALF_STEPS_PER_OCTAVE
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading a sound's settings from the set's data: a patch spec is a mapping of names, as the tracker's
//! `sound_spec.rs` writes it, read here with a default for anything left out, so that an older or newer tracker never
//! crashes the daemon.

use llamatron_core::data::Data;

/// A setting of a mapping by name, or None.
pub fn field<'a>(value: &'a Data, name: &str) -> Option<&'a Data> {
    value.get(name)
}

/// A number of a mapping by name, or the default where it is missing or not a number.
pub fn number(value: &Data, name: &str, default: f64) -> f64 {
    field(value, name).and_then(as_number).unwrap_or(default)
}

/// A value as a number, a whole number or a float. A whole number reads through an i64, as the backend has always
/// read one.
pub fn as_number(value: &Data) -> Option<f64> {
    match value {
        Data::Float(float) => Some(*float),
        whole => whole.as_i64().map(|whole| whole as f64),
    }
}

/// A word of a mapping by name, or the default.
pub fn word<'a>(value: &'a Data, name: &str, default: &'a str) -> &'a str {
    field(value, name).and_then(Data::as_str).unwrap_or(default)
}

/// A truth of a mapping by name, which is off where the mapping says nothing.
pub fn is_on(value: &Data, name: &str) -> bool {
    field(value, name).and_then(Data::as_bool).unwrap_or_default()
}

/// A truth of a mapping by name, which is on where the mapping says nothing.
pub fn is_not_off(value: &Data, name: &str) -> bool {
    field(value, name).and_then(Data::as_bool) != Some(false)
}

/// A list of a mapping by name, or an empty one.
pub fn list<'a>(value: &'a Data, name: &str) -> &'a [Data] {
    field(value, name).and_then(Data::as_list).unwrap_or(&[])
}

/// A list of numbers of a mapping by name.
pub fn numbers(value: &Data, name: &str) -> Vec<f64> {
    list(value, name).iter().filter_map(as_number).collect()
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's data as the values a sound's and the mixers' compilers read, through the rmpv crate: the one place a
//! sound or the mixers, sent as the set's data, become what `Patch::compiled` and `Mixers::compiled` take.

use llamatron_core::data::Data;
use rmpv::Value;

/// Set data as the values the compilers read.
pub fn value_of(data: &Data) -> Value {
    match data {
        Data::Null => Value::Nil,
        Data::Bool(value) => Value::Boolean(*value),
        Data::Whole(value) => Value::from(*value as i64),
        Data::Float(value) => Value::F64(*value),
        Data::Text(text) => Value::from(text.as_str()),
        Data::List(items) => Value::Array(items.iter().map(value_of).collect()),
        Data::Map(pairs) => {
            Value::Map(pairs.iter().map(|(key, value)| (value_of(key), value_of(value))).collect())
        }
    }
}

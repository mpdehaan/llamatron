// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file's data as a safe YAML loader loads it: nothing, true or false, a whole number, a float, a fraction such as
//! 1/16, text, a list, or a mapping that keeps its keys in the order the file gives them; and a block of bytes, such as a plugin's saved state,
//! shared by every copy of the set that has it and written in the file as base64 text; and how a value writes itself in
//! a message. The model reads the YAML into it and writes it back out (its `file::data` module).

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use llamatron_math::constants::yaml_words;
use llamatron_math::number::shortest_float_text;
use llamatron_math::rational::Rational;
use llamatron_strings::{reprs, TemplateValue};

#[derive(Clone, Debug, PartialEq)]
pub enum Data {
    Null,
    Bool(bool),
    Whole(i128),
    Float(f64),
    /// An exact number that is not whole, saved as its fraction, such as a length of 1/16.
    Fraction(Rational),
    Text(String),
    List(Vec<Data>),
    Map(Vec<(Data, Data)>),
    /// One copy of a block of bytes, shared by every copy of the data, so that the undo history's steps share a
    /// plugin's state rather than each copying it (3957 A).
    Bytes(Arc<[u8]>),
}

impl Data {
    /// A block of bytes as the text a file writes it as: base64.
    pub fn bytes_text(bytes: &[u8]) -> String {
        STANDARD.encode(bytes)
    }
}

/// The place of a mapping's text key among its pairs, or None where the mapping has no such key.
fn place_of(pairs: &[(Data, Data)], key: &str) -> Option<usize> {
    pairs.iter().position(|(found, _)| matches!(found, Data::Text(text) if text == key))
}

impl Data {
    pub fn text(value: &str) -> Data {
        Data::Text(value.to_string())
    }

    /// A mapping's value under a text key, or None.
    pub fn get(&self, key: &str) -> Option<&Data> {
        match self {
            Data::Map(pairs) => place_of(pairs, key).map(|place| &pairs[place].1),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Data::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Data]> {
        match self {
            Data::List(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&[(Data, Data)]> {
        match self {
            Data::Map(pairs) => Some(pairs),
            _ => None,
        }
    }

    /// A list's items; none where it is no list.
    pub fn items(&self) -> &[Data] {
        self.as_list().unwrap_or_default()
    }

    /// A mapping's pairs, each key with its value, in order; none where it is no mapping.
    pub fn pairs(&self) -> &[(Data, Data)] {
        self.as_map().unwrap_or_default()
    }

    /// A whole number, true and false not counted, as Python's is_whole_number has it.
    pub fn as_whole(&self) -> Option<i128> {
        match self {
            Data::Whole(whole) => Some(*whole),
            _ => None,
        }
    }

    /// True or false, or None for any other value.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Data::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Data::Null)
    }

    /// A whole number as an i64, true and false not counted, or None for any other value and one an i64 cannot hold.
    pub fn as_i64(&self) -> Option<i64> {
        self.as_whole().and_then(|whole| i64::try_from(whole).ok())
    }

    /// Whether the value is true; any other value, false and nothing among them, is not.
    pub fn is_true(&self) -> bool {
        matches!(self, Data::Bool(true))
    }

    /// Whether the value is what Python takes as true: not nothing, false, zero or empty.
    pub fn is_truthy(&self) -> bool {
        match self {
            Data::Null | Data::Bool(false) => false,
            Data::Whole(number) => *number != 0,
            Data::Text(text) => !text.is_empty(),
            Data::List(items) => !items.is_empty(),
            Data::Map(pairs) => !pairs.is_empty(),
            _ => true,
        }
    }

    /// A whole number as a stored value.
    pub fn whole(value: i64) -> Data {
        Data::Whole(i128::from(value))
    }

    /// An exact number as the file holds it: a whole number when it is whole, else a decimal.
    pub fn exact(value: Rational) -> Data {
        if value.is_whole() {
            Data::Whole(value.numerator())
        } else {
            Data::Float(value.to_float())
        }
    }

    /// An exact length as the file saves it: a whole number when it is whole, else its fraction, such as 3/16.
    pub fn fraction(value: Rational) -> Data {
        if value.is_whole() {
            return Data::Whole(value.numerator());
        }
        Data::Fraction(value)
    }

    /// An exact number: a whole number or a fraction as itself, a float as the exact number it is; None for any other
    /// value, text among them.
    pub fn as_rational(&self) -> Option<Rational> {
        match self {
            Data::Whole(whole) => Some(Rational::whole(*whole)),
            Data::Fraction(fraction) => Some(*fraction),
            Data::Float(float) if float.is_finite() => Some(Rational::from_float(*float)),
            _ => None,
        }
    }

    /// A mapping of text keys to values, in the order given.
    pub fn map_of(pairs: Vec<(&str, Data)>) -> Data {
        Data::Map(pairs.into_iter().map(|(key, value)| (Data::text(key), value)).collect())
    }

    /// Set a mapping's value under a text key, in place where the key is there, at the end where it is not.
    pub fn set(&mut self, key: &str, value: Data) {
        if let Data::Map(pairs) = self {
            match place_of(pairs, key) {
                Some(place) => pairs[place].1 = value,
                None => pairs.push((Data::text(key), value)),
            }
        }
    }

    /// Set each of another mapping's values under its text key, as set does.
    pub fn set_all(&mut self, other: &Data) {
        for (key, value) in other.as_map().into_iter().flatten() {
            if let Data::Text(key) = key {
                self.set(key, value.clone());
            }
        }
    }

    /// Take a mapping's value away under a text key.
    pub fn remove(&mut self, key: &str) -> Option<Data> {
        let Data::Map(pairs) = self else { return None };
        Some(pairs.remove(place_of(pairs, key)?).1)
    }

    /// The value as Python's str() writes it, for a message: text as it is, the rest as repr() writes it.
    pub fn as_written(&self) -> String {
        match self {
            Data::Text(text) => text.clone(),
            other => other.single_quoted(),
        }
    }

    /// The value as Python's repr() writes it: `'abc'`, `5`, `0.25`, `True`, `None`, `[1, 'a']`, `{'a': 1}`.
    pub fn single_quoted(&self) -> String {
        match self {
            Data::Null => "None".into(),
            Data::Bool(flag) => if *flag { "True" } else { "False" }.into(),
            Data::Whole(whole) => whole.to_string(),
            Data::Float(float) if float.is_nan() => yaml_words::NAN.into(),
            Data::Float(float) if float.is_infinite() => {
                if *float > 0.0 { yaml_words::INF } else { "-inf" }.into()
            }
            Data::Float(float) => shortest_float_text(*float),
            Data::Fraction(fraction) => fraction.to_string(),
            Data::Text(text) => llamatron_strings::template::single_quoted(text),
            Data::List(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(Data::single_quoted)
                    .collect::<Vec<_>>()
                    .join(reprs::REPR_ITEMS_JOIN)
            ),
            Data::Map(pairs) => format!(
                "{{{}}}",
                pairs
                    .iter()
                    .map(|(key, value)| format!(
                        "{}: {}",
                        key.single_quoted(),
                        value.single_quoted()
                    ))
                    .collect::<Vec<_>>()
                    .join(reprs::REPR_ITEMS_JOIN)
            ),
            Data::Bytes(bytes) => {
                llamatron_strings::template::single_quoted(&Data::bytes_text(bytes))
            }
        }
    }
}

impl From<bool> for Data {
    fn from(flag: bool) -> Data {
        Data::Bool(flag)
    }
}

impl From<i64> for Data {
    fn from(whole: i64) -> Data {
        Data::whole(whole)
    }
}

impl From<f64> for Data {
    fn from(float: f64) -> Data {
        Data::Float(float)
    }
}

impl From<&str> for Data {
    fn from(text: &str) -> Data {
        Data::text(text)
    }
}

impl From<&Data> for TemplateValue {
    /// A value for a message, which a template writes as str() or, with !r, as repr() writes it.
    fn from(data: &Data) -> TemplateValue {
        match (data, data.as_i64()) {
            (_, Some(whole)) => TemplateValue::Whole(whole),
            (Data::Float(float), _) => TemplateValue::Float(*float),
            (Data::Text(text), _) => TemplateValue::Text(text.clone()),
            (other, _) => {
                TemplateValue::Shown { shown: other.as_written(), repr: other.single_quoted() }
            }
        }
    }
}

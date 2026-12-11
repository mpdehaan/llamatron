// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file's data as a safe YAML loader loads it: nothing, true or false, a whole number, a float, text, a list, or a
//! mapping that keeps its keys in the order the file gives them; and how a value writes itself in a message. The model
//! reads the YAML into it and writes it back out (its `file::data` module).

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
    Text(String),
    List(Vec<Data>),
    Map(Vec<(Data, Data)>),
}

impl Data {
    pub fn text(value: &str) -> Data {
        Data::Text(value.to_string())
    }

    /// A mapping's value under a text key, or None.
    pub fn get(&self, key: &str) -> Option<&Data> {
        match self {
            Data::Map(pairs) => pairs
                .iter()
                .find(|(found, _)| matches!(found, Data::Text(text) if text == key))
                .map(|(_, value)| value),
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

    /// A whole number as an i64, true and false not counted, or None for any other value.
    pub fn as_i64(&self) -> Option<i64> {
        self.as_whole().map(|whole| whole as i64)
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

    /// The value as written, or None for nothing.
    pub fn as_text(&self) -> Option<String> {
        (!self.is_null()).then(|| self.as_written())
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

    /// A setting's text as stored, or nothing.
    pub fn optional_text(text: Option<String>) -> Option<Data> {
        text.map(Data::Text)
    }

    /// A setting's whole number as stored, or nothing.
    pub fn optional_whole(whole: Option<i64>) -> Option<Data> {
        whole.map(Data::whole)
    }

    /// A setting's exact number as stored, or nothing.
    pub fn optional_exact(exact: Option<Rational>) -> Option<Data> {
        exact.map(Data::exact)
    }

    /// A setting's names stored as a list, or nothing when there are none.
    pub fn listed(names: Option<Vec<String>>) -> Option<Data> {
        names
            .filter(|names| !names.is_empty())
            .map(|names| Data::List(names.into_iter().map(Data::Text).collect()))
    }

    /// A mapping of text keys to values, in the order given.
    pub fn map_of(pairs: Vec<(&str, Data)>) -> Data {
        Data::Map(pairs.into_iter().map(|(key, value)| (Data::text(key), value)).collect())
    }

    /// A whole or a decimal number as a decimal, or None for anything else.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Data::Whole(whole) => Some(*whole as f64),
            Data::Float(float) => Some(*float),
            _ => None,
        }
    }

    /// Set a mapping's value under a text key, in place where the key is there, at the end where it is not.
    pub fn set(&mut self, key: &str, value: Data) {
        if let Data::Map(pairs) = self {
            match pairs
                .iter_mut()
                .find(|(found, _)| matches!(found, Data::Text(text) if text == key))
            {
                Some(pair) => pair.1 = value,
                None => pairs.push((Data::text(key), value)),
            }
        }
    }

    /// Take a mapping's value away under a text key.
    pub fn remove(&mut self, key: &str) -> Option<Data> {
        let Data::Map(pairs) = self else { return None };
        let place =
            pairs.iter().position(|(found, _)| matches!(found, Data::Text(text) if text == key))?;
        Some(pairs.remove(place).1)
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
        match data {
            Data::Whole(whole) => TemplateValue::Whole(*whole as i64),
            Data::Float(float) => TemplateValue::Float(*float),
            Data::Text(text) => TemplateValue::Text(text.clone()),
            other => {
                TemplateValue::Shown { shown: other.as_written(), repr: other.single_quoted() }
            }
        }
    }
}

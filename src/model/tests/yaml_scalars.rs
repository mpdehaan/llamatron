// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron reads every plain scalar as PyYAML reads it: tests/data/yaml_scalar_cases.txt, written once
//! from PyYAML itself.

use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_model::file::data::loading::{load, resolved};
use llamatron_strings::characters;

const CASES: &str = include_str!("data/yaml_scalar_cases.txt");

fn kind_and_repr(data: &Data) -> (String, String) {
    match data {
        Data::Null => (test_names::NULL.into(), "None".into()),
        Data::Bool(flag) => (test_names::BOOL.into(), if *flag { "True" } else { "False" }.into()),
        Data::Whole(whole) => (test_names::INT.into(), whole.to_string()),
        Data::Float(float) if float.is_nan() => (test_names::FLOAT.into(), test_names::NAN.into()),
        Data::Float(float) if float.is_infinite() => {
            (test_names::FLOAT.into(), if *float > 0.0 { test_names::INF } else { "-inf" }.into())
        }
        Data::Float(float) => {
            (test_names::FLOAT.into(), llamatron_math::number::shortest_float_text(*float))
        }
        Data::Text(text) => (test_names::STR.into(), format!("'{text}'")),
        // Past YAML 1.1, llamatron reads the text of a fraction, which PyYAML reads as text, as the fraction itself.
        Data::Fraction(fraction) => (test_names::STR.into(), format!("'{fraction}'")),
        _ => (test_names::OTHER.into(), String::new()),
    }
}

/// A plain fraction loads as its number, and a quoted one, such as a time signature, as text.
#[test]
fn a_plain_fraction_loads_as_its_number_and_a_quoted_one_as_text() {
    let (three, eighths) = (3, 8);
    let quoted = "'6/8'";
    let fraction = Rational::new(three, eighths);
    let loaded = load(&format!("[{fraction}, {quoted}]")).expect("a list");
    let expected =
        Data::List(vec![Data::Fraction(fraction), Data::text(quoted.trim_matches('\''))]);
    assert_eq!(loaded, expected);
}

#[test]
fn every_plain_scalar_reads_as_pyyaml_reads_it() {
    let mut wrong = Vec::new();
    for line in CASES.lines() {
        let fields: Vec<&str> = line.split(characters::TAB).collect();
        let [text, kind, repr] = fields[..] else { panic!("a case of the wrong shape: {line:?}") };
        let (found_kind, found_repr) = kind_and_repr(&resolved(text));
        if (found_kind.as_str(), found_repr.as_str()) != (kind, repr) {
            wrong.push(format!("{text:?}: PyYAML {kind} {repr}, here {found_kind} {found_repr}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The made-up names this file's tests give what they make.
mod test_names {
    pub(crate) const BOOL: &str = "bool";
    pub(crate) const FLOAT: &str = "float";
    pub(crate) const INF: &str = "inf";
    pub(crate) const INT: &str = "int";
    pub(crate) const NAN: &str = "nan";
    pub(crate) const NULL: &str = "null";
    pub(crate) const OTHER: &str = "other";
    pub(crate) const STR: &str = "str";
}

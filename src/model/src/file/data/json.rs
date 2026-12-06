// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Data as JSON, as Python's json.dumps writes it: on one line, the form the comparisons' answers hold; or laid out a
//! line for each member of a mapping and each item of a list of mappings, every other list written inline on one line,
//! so that a long list of short lists stays one line an entry.

use llamatron_names::characters::FIRST_PRINTABLE;
use llamatron_names::{characters, yaml_words};

use crate::file::data::written::json_text;
use crate::file::data::Data;

/// Data as JSON laid out a line for each member of a mapping and each item of a list that holds a mapping, nested ones
/// indented; every other list and value written inline on one line, ended by a newline.
pub fn json_with_inline_lists(data: &Data) -> String {
    let mut out = String::new();
    write_laid_out(data, "", &mut out);
    out.push(characters::NEWLINE);
    out
}

/// One value at an indent: a mapping or a list of mappings opened, a line for each entry one level deeper, then closed
/// at the indent; any other value inline.
fn write_laid_out(data: &Data, indent: &str, out: &mut String) {
    let nested = format!("{indent}{}", yaml_words::INDENT);
    match data {
        Data::Map(pairs) => {
            out.push(characters::OPENING_BRACE);
            for (place, (key, value)) in pairs.iter().enumerate() {
                start_entry(place, &nested, out);
                out.push_str(&json_key(key));
                out.push_str(yaml_words::KEY_SEPARATOR);
                write_laid_out(value, &nested, out);
            }
            close(indent, characters::CLOSING_BRACE, out);
        }
        Data::List(items) if holds_a_mapping(items) => {
            out.push(characters::OPENING_BRACKET);
            for (place, item) in items.iter().enumerate() {
                start_entry(place, &nested, out);
                write_laid_out(item, &nested, out);
            }
            close(indent, characters::CLOSING_BRACKET, out);
        }
        other => out.push_str(&json(other)),
    }
}

/// The start of an entry's line: the comma that ends the entry before it, if any, then a new line at the indent.
fn start_entry(place: usize, indent: &str, out: &mut String) {
    if place > 0 {
        out.push(characters::LIST_SEPARATOR);
    }
    out.push(characters::NEWLINE);
    out.push_str(indent);
}

fn close(indent: &str, bracket: char, out: &mut String) {
    out.push(characters::NEWLINE);
    out.push_str(indent);
    out.push(bracket);
}

fn holds_a_mapping(items: &[Data]) -> bool {
    items.iter().any(|item| matches!(item, Data::Map(_)))
}

/// Data as Python's json.dumps writes it, with its default separators, keys in their order, every key made text.
pub fn json(data: &Data) -> String {
    match data {
        Data::Null => yaml_words::NULL.into(),
        Data::Bool(flag) => if *flag {
            yaml_words::TRUE
        } else {
            yaml_words::FALSE
        }
        .into(),
        Data::Whole(whole) => whole.to_string(),
        Data::Float(float) if float.is_nan() => "NaN".into(),
        Data::Float(float) if float.is_infinite() => if *float > 0.0 {
            "Infinity"
        } else {
            "-Infinity"
        }
        .into(),
        Data::Float(float) => llamatron_math::number::shortest_float_text(*float),
        Data::Text(text) => json_text(text),
        Data::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(json)
                .collect::<Vec<_>>()
                .join(yaml_words::ITEM_SEPARATOR)
        ),
        Data::Map(pairs) => format!(
            "{{{}}}",
            pairs
                .iter()
                .map(|(key, value)| format!("{}: {}", json_key(key), json(value)))
                .collect::<Vec<_>>()
                .join(yaml_words::ITEM_SEPARATOR)
        ),
    }
}

/// A mapping's key as json.dumps writes one: text as it is, a number or flag as its text.
pub fn json_key(key: &Data) -> String {
    match key {
        Data::Text(text) => json_text(text),
        Data::Null => "\"null\"".into(),
        Data::Bool(flag) => format!(
            "\"{}\"",
            if *flag {
                yaml_words::TRUE
            } else {
                yaml_words::FALSE
            }
        ),
        Data::Whole(whole) => format!("\"{whole}\""),
        Data::Float(float) => format!(
            "\"{}\"",
            llamatron_math::number::shortest_float_text(*float)
        ),
        other => json(other),
    }
}

/// Data as JSON, which the harness reads back as YAML.
pub fn json_written(data: &Data, out: &mut String) {
    match data {
        Data::Null => out.push_str(yaml_words::NULL),
        Data::Bool(value) => out.push_str(if *value {
            yaml_words::TRUE
        } else {
            yaml_words::FALSE
        }),
        Data::Whole(value) => out.push_str(&value.to_string()),
        Data::Float(value) => out.push_str(&llamatron_math::number::shortest_float_text(*value)),
        Data::Text(text) => {
            out.push(characters::QUOTE);
            for character in text.chars() {
                match character {
                    characters::QUOTE => out.push_str("\\\""),
                    characters::BACKSLASH => out.push_str("\\\\"),
                    characters::NEWLINE => out.push_str("\\n"),
                    character if (character as u32) < FIRST_PRINTABLE => {
                        out.push_str(&format!("\\u{:04x}", character as u32));
                    }
                    character => out.push(character),
                }
            }
            out.push(characters::QUOTE);
        }
        Data::List(items) => {
            out.push(characters::OPENING_BRACKET);
            for (place, item) in items.iter().enumerate() {
                if place > 0 {
                    out.push_str(yaml_words::ITEM_SEPARATOR);
                }
                json_written(item, out);
            }
            out.push(characters::CLOSING_BRACKET);
        }
        Data::Map(pairs) => {
            out.push(characters::OPENING_BRACE);
            for (place, (key, value)) in pairs.iter().enumerate() {
                if place > 0 {
                    out.push_str(yaml_words::ITEM_SEPARATOR);
                }
                json_written(&Data::text(&key.as_written()), out);
                out.push_str(yaml_words::KEY_SEPARATOR);
                json_written(value, out);
            }
            out.push(characters::CLOSING_BRACE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::data::loading::load;

    /// A mapping with a list of mappings, a nested mapping, inline lists of lists and a key that is not a plain word
    /// reads back as the same data.
    #[test]
    fn json_with_inline_lists_reads_back_as_written() {
        let count = 3;
        let first = 1;
        let second = 2;
        let (window_key, next_key) = ("window", "next");
        let (plain_key, spaced_key) = ("work", "a key with spaces");
        let (nested_key, inner_key) = ("nested", "inner");
        let (list_key, inner_value) = ("chains", "value");
        let window = Data::List(vec![
            Data::List(vec![Data::text("I"), Data::Whole(first)]),
            Data::List(vec![Data::text("V7/IV"), Data::Whole(second)]),
        ]);
        let entry = Data::Map(vec![
            (Data::text(window_key), window),
            (Data::text(next_key), Data::List(vec![Data::Whole(count)])),
        ]);
        let pairs = vec![
            (Data::text(plain_key), Data::text("a piece: with a colon")),
            (Data::text(spaced_key), Data::Whole(count)),
            (
                Data::text(nested_key),
                Data::Map(vec![(Data::text(inner_key), Data::text(inner_value))]),
            ),
            (Data::text(list_key), Data::List(vec![entry.clone(), entry])),
        ];
        let data = Data::Map(pairs);
        let written = json_with_inline_lists(&data);
        assert_eq!(load(&written).unwrap(), data);
    }
}

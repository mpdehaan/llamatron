// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Data as JSON on one line, its lists and mappings inline, as Python's json.dumps writes it: the form the comparisons'
//! answers hold, and the inline lists a YAML file may hold.

use llamatron_names::characters::FIRST_PRINTABLE;
use llamatron_names::{characters, yaml_words};

use crate::file::data::written::json_text;
use crate::file::data::Data;

/// A mapping as YAML, a line for each key, with each list that holds no mapping written inline, as JSON on one line,
/// which YAML reads as its own inline form: a long list of short lists stays one line an entry. A mapping nested in a
/// mapping, and a list of mappings, are laid out the same way under their key, each mapping in a list starting on its
/// item's dash.
pub fn yaml_with_inline_lists(pairs: &[(Data, Data)]) -> String {
    let mut out = String::new();
    write_mapping(pairs, &MappingIndent::level(String::new()), &mut out);
    out
}

/// Where a mapping's lines start: its first line, which in a list follows the item's dash, and the lines after.
struct MappingIndent {
    first: String,
    rest: String,
}

impl MappingIndent {
    /// A mapping whose lines all start at one indent.
    fn level(indent: String) -> MappingIndent {
        MappingIndent {
            first: indent.clone(),
            rest: indent,
        }
    }

    /// A mapping that is an item of a list at an indent: its first line on the item's dash, the rest under it.
    fn list_item(indent: &str) -> MappingIndent {
        MappingIndent {
            first: format!("{indent}{}{}", yaml_words::ITEM_START, characters::SPACE),
            rest: format!("{indent}{}", yaml_words::INDENT),
        }
    }
}

fn write_mapping(pairs: &[(Data, Data)], indent: &MappingIndent, out: &mut String) {
    for (place, (key, value)) in pairs.iter().enumerate() {
        let start = if place == 0 {
            &indent.first
        } else {
            &indent.rest
        };
        out.push_str(&format!("{start}{}{}", yaml_key(key), yaml_words::KEY_END));
        let nested = format!("{}{}", indent.rest, yaml_words::INDENT);
        match value {
            Data::Map(inner) => {
                out.push(characters::NEWLINE);
                write_mapping(inner, &MappingIndent::level(nested), out);
            }
            Data::List(items) if holds_a_mapping(items) => {
                out.push(characters::NEWLINE);
                write_list(items, &nested, out);
            }
            other => {
                out.push(characters::SPACE);
                out.push_str(&json(other));
                out.push(characters::NEWLINE);
            }
        }
    }
}

fn write_list(items: &[Data], indent: &str, out: &mut String) {
    for item in items {
        if let Data::Map(pairs) = item {
            write_mapping(pairs, &MappingIndent::list_item(indent), out);
            continue;
        }
        out.push_str(&format!(
            "{indent}{}{}{}",
            yaml_words::ITEM_START,
            characters::SPACE,
            json(item)
        ));
        out.push(characters::NEWLINE);
    }
}

fn holds_a_mapping(items: &[Data]) -> bool {
    items.iter().any(|item| matches!(item, Data::Map(_)))
}

/// A mapping's key as YAML writes it: a word of letters, digits and underscores plain, anything else quoted.
fn yaml_key(key: &Data) -> String {
    match key {
        Data::Text(text) if is_plain_word(text) => text.clone(),
        other => json_key(other),
    }
}

fn is_plain_word(text: &str) -> bool {
    text.chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && text.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == characters::WORD_JOINER
        })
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
    fn yaml_with_inline_lists_reads_back_as_written() {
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
        let written = yaml_with_inline_lists(&pairs);
        assert_eq!(load(&written).unwrap(), Data::Map(pairs));
    }
}

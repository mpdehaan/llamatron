// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Data as JSON, as Python's json.dumps writes it: on one line, the form the comparisons' answers hold; or laid out as
//! json.dumps writes it with an indent of one, a line for each member and each item, the form the comparisons' stored
//! checksums are kept in.

use llamatron_core::data::Data;
use llamatron_strings::characters;
use llamatron_strings::characters::FIRST_PRINTABLE;

use crate::file::constants::yaml_words;
use crate::file::data::written::json_text;

/// Data as Python's json.dumps writes it, with its default separators, keys in their order, every key made text.
pub fn json(data: &Data) -> String {
    match data {
        Data::Null => yaml_words::NULL.into(),
        Data::Bool(flag) => if *flag { yaml_words::TRUE } else { yaml_words::FALSE }.into(),
        Data::Whole(whole) => whole.to_string(),
        Data::Float(float) if float.is_nan() => "NaN".into(),
        Data::Float(float) if float.is_infinite() => {
            if *float > 0.0 { "Infinity" } else { "-Infinity" }.into()
        }
        Data::Float(float) => llamatron_math::number::shortest_float_text(*float),
        // JSON has no fraction: one is written as the text of its fraction.
        Data::Fraction(fraction) => json_text(&fraction.to_string()),
        Data::Text(text) => json_text(text),
        Data::List(items) => format!(
            "[{}]",
            items.iter().map(json).collect::<Vec<_>>().join(yaml_words::ITEM_SEPARATOR)
        ),
        Data::Map(pairs) => format!(
            "{{{}}}",
            pairs
                .iter()
                .map(|(key, value)| format!("{}: {}", json_key(key), json(value)))
                .collect::<Vec<_>>()
                .join(yaml_words::ITEM_SEPARATOR)
        ),
        Data::Bytes(bytes) => json_text(&Data::bytes_text(bytes)),
    }
}

/// What each level of laid-out JSON is indented by, past the level that holds it.
const LAID_OUT_INDENT: &str = " ";

/// Data as Python's json.dumps writes it with an indent of one: each member of a mapping and each item of a list on a
/// line of its own, one space deeper than the mapping or the list that holds it, an empty one written as `{}` or `[]`.
pub fn json_laid_out(data: &Data) -> String {
    let mut out = String::new();
    write_laid_out(data, 0, &mut out);
    out
}

fn write_laid_out(data: &Data, depth: usize, out: &mut String) {
    match data {
        Data::List(items) if !items.is_empty() => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                start_laid_out_entry(index, depth + 1, out);
                write_laid_out(item, depth + 1, out);
            }
            start_laid_out_line(depth, out);
            out.push(']');
        }
        Data::Map(pairs) if !pairs.is_empty() => {
            out.push('{');
            for (index, (key, value)) in pairs.iter().enumerate() {
                start_laid_out_entry(index, depth + 1, out);
                out.push_str(&json_key(key));
                out.push_str(yaml_words::KEY_SEPARATOR);
                write_laid_out(value, depth + 1, out);
            }
            start_laid_out_line(depth, out);
            out.push('}');
        }
        other => out.push_str(&json(other)),
    }
}

/// The comma that ends the entry before, where there is one, and the line an entry at a depth starts on.
fn start_laid_out_entry(index: usize, depth: usize, out: &mut String) {
    if index > 0 {
        out.push(',');
    }
    start_laid_out_line(depth, out);
}

fn start_laid_out_line(depth: usize, out: &mut String) {
    out.push(characters::NEWLINE);
    out.push_str(&LAID_OUT_INDENT.repeat(depth));
}

/// A mapping's key as json.dumps writes one: text as it is, a number or flag as its text.
pub(crate) fn json_key(key: &Data) -> String {
    match key {
        Data::Text(text) => json_text(text),
        Data::Null => "\"null\"".into(),
        Data::Bool(flag) => {
            format!("\"{}\"", if *flag { yaml_words::TRUE } else { yaml_words::FALSE })
        }
        Data::Whole(whole) => format!("\"{whole}\""),
        Data::Float(float) => {
            format!("\"{}\"", llamatron_math::number::shortest_float_text(*float))
        }
        other => json(other),
    }
}

/// Data as JSON, which the harness reads back as YAML.
pub fn json_written(data: &Data, out: &mut String) {
    match data {
        Data::Bytes(bytes) => json_written(&Data::text(&Data::bytes_text(bytes)), out),
        Data::Null => out.push_str(yaml_words::NULL),
        Data::Bool(value) => {
            out.push_str(if *value { yaml_words::TRUE } else { yaml_words::FALSE });
        }
        Data::Whole(value) => out.push_str(&value.to_string()),
        Data::Float(value) => out.push_str(&llamatron_math::number::shortest_float_text(*value)),
        // Read back as YAML, a fraction written as itself reads back as the fraction.
        Data::Fraction(fraction) => out.push_str(&fraction.to_string()),
        Data::Text(text) => {
            out.push('"');
            for character in text.chars() {
                match character {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    characters::NEWLINE => out.push_str("\\n"),
                    character if (character as u32) < FIRST_PRINTABLE => {
                        out.push_str(&format!("\\u{:04x}", character as u32));
                    }
                    character => out.push(character),
                }
            }
            out.push('"');
        }
        Data::List(items) => {
            out.push('[');
            for (place, item) in items.iter().enumerate() {
                if place > 0 {
                    out.push_str(yaml_words::ITEM_SEPARATOR);
                }
                json_written(item, out);
            }
            out.push(']');
        }
        Data::Map(pairs) => {
            out.push('{');
            for (place, (key, value)) in pairs.iter().enumerate() {
                if place > 0 {
                    out.push_str(yaml_words::ITEM_SEPARATOR);
                }
                json_written(&Data::text(&key.as_written()), out);
                out.push_str(yaml_words::KEY_SEPARATOR);
                json_written(value, out);
            }
            out.push('}');
        }
    }
}

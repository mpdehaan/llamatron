// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value written out: for a message, as the frozen answers write it, as YAML, and a text or a float in the
//! file's own form.

use llamatron_math::number::shortest_float_text;
use llamatron_names::characters::FIRST_PRINTABLE;
use llamatron_names::{characters, yaml_words};
use llamatron_strings::reprs;

use crate::file::data::{Data, NotYaml};

/// A backspace, written escaped in a quoted text.
const BACKSPACE: char = '\u{8}';

/// A form feed, written escaped in a quoted text.
const FORM_FEED: char = '\u{c}';

/// A JSON text's two quotes; the last printable ASCII character, the tilde, which with those from the space on it
/// writes as themselves; and the most UTF-16 units a character takes, a surrogate pair.
const QUOTES: usize = 2;
const LAST_PRINTABLE: u32 = 0x7E;
const MOST_UTF16_UNITS: usize = 2;

impl From<&Data> for llamatron_strings::Value {
    /// A value for a message, which a template writes as str() or, with !r, as repr() writes it.
    fn from(data: &Data) -> llamatron_strings::Value {
        match data {
            Data::Whole(whole) => llamatron_strings::Value::Whole(*whole as i64),
            Data::Float(float) => llamatron_strings::Value::Float(*float),
            Data::Text(text) => llamatron_strings::Value::Text(text.clone()),
            other => llamatron_strings::Value::Shown {
                shown: other.as_written(),
                repr: other.single_quoted(),
            },
        }
    }
}

/// A value as a YAML document, through yaml-rust2's emitter, for a file other than a set file, whose own layout
/// `writing::dump_file_layout` keeps.
pub fn dump(data: &Data) -> Result<String, NotYaml> {
    let mut written = String::new();
    yaml_rust2::YamlEmitter::new(&mut written)
        .dump(&yaml_of(data))
        .map_err(|problem| NotYaml(problem.to_string()))?;
    // The emitter starts the document with its marker; the file holds the document alone.
    let body = written.strip_prefix("---\n").unwrap_or(&written);
    Ok(format!("{body}\n"))
}

/// A value as yaml-rust2's own.
fn yaml_of(data: &Data) -> yaml_rust2::Yaml {
    use yaml_rust2::Yaml;
    match data {
        Data::Null => Yaml::Null,
        Data::Bool(flag) => Yaml::Boolean(*flag),
        Data::Whole(whole) => Yaml::Integer(*whole as i64),
        Data::Float(float) => Yaml::Real(yaml_float(*float)),
        Data::Text(text) => Yaml::String(text.clone()),
        Data::List(items) => Yaml::Array(items.iter().map(yaml_of).collect()),
        Data::Map(pairs) => Yaml::Hash(
            pairs
                .iter()
                .map(|(key, value)| (yaml_of(key), yaml_of(value)))
                .collect(),
        ),
    }
}

/// A text as Python's json.dumps writes it: in double quotes, every character beyond ASCII as \u escapes.
pub fn json_text(text: &str) -> String {
    let mut written = String::with_capacity(text.len() + QUOTES);
    written.push(characters::QUOTE);
    for character in text.chars() {
        match character {
            characters::QUOTE => written.push_str("\\\""),
            characters::BACKSLASH => written.push_str("\\\\"),
            characters::NEWLINE => written.push_str("\\n"),
            characters::CARRIAGE_RETURN => written.push_str("\\r"),
            characters::TAB => written.push_str("\\t"),
            BACKSPACE => written.push_str("\\b"),
            FORM_FEED => written.push_str("\\f"),
            _ if (character as u32) < FIRST_PRINTABLE || (character as u32) > LAST_PRINTABLE => {
                let mut units = [0u16; MOST_UTF16_UNITS];
                for unit in character.encode_utf16(&mut units) {
                    written.push_str(&format!("\\u{unit:04x}"));
                }
            }
            _ => written.push(character),
        }
    }
    written.push(characters::QUOTE);
    written
}

/// A float as PyYAML's safe_dump writes it: Python's repr in lower case, `.0` put before an exponent with no point, and
/// `.inf`, `-.inf`, `.nan`.
pub fn yaml_float(value: f64) -> String {
    if value.is_nan() {
        return ".nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { ".inf" } else { "-.inf" }.to_string();
    }
    let text = shortest_float_text(value).to_lowercase();
    if !text.contains(characters::DECIMAL_POINT) && text.contains(characters::EXPONENT_MARK) {
        return text.replacen(characters::EXPONENT_MARK, ".0e", 1);
    }
    text
}

impl Data {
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
            Data::Float(float) if float.is_infinite() => if *float > 0.0 {
                yaml_words::INF
            } else {
                "-inf"
            }
            .into(),
            Data::Float(float) => shortest_float_text(*float),
            Data::Text(text) => llamatron_strings::fill::single_quoted(text),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_and_floats_are_written_in_the_files_form() {
        assert_eq!(json_text("é \"x\""), "\"\\u00e9 \\\"x\\\"\"");
        let (huge, quarter) = (1e16, 0.25);
        assert_eq!(yaml_float(huge), "1.0e+16");
        assert_eq!(yaml_float(quarter), "0.25");
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file's data as a safe YAML loader loads it: nothing, true or
//! false, a whole number, a float, text, a list, or a mapping that keeps its keys in the order the file gives them.
//!
//! The file is read by yaml-rust2 for its structure, and each plain scalar's kind is decided by PyYAML's own rules, YAML
//! 1.1's, so that llamatron reads every set as llamatron reads it: `on`, `yes` and `True` are true, `010` is eight, `1:30`
//! is ninety, `1.5` and `1.0e+3` are floats, `1e3` and `1/4` are text, and `~`, `null` or nothing is nothing.

use llamatron_math::number::shortest_float_text;
use llamatron_names::characters;
use llamatron_names::characters::{DECIMAL_RADIX, FIRST_PRINTABLE, HEX_RADIX};
use llamatron_names::fill;
use llamatron_names::words;
use llamatron_strings::errors;
use llamatron_strings::named;
use llamatron_strings::reprs;
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::TScalarStyle;

/// The lowest digit, and the highest of a binary number.
const LOWEST_DIGIT: char = '0';
const HIGHEST_BINARY_DIGIT: char = '1';
/// The zero an octal number starts with in YAML 1.1.
const OCTAL_PREFIX: char = '0';
/// The highest digit of an octal number.
const HIGHEST_OCTAL_DIGIT: char = '7';
/// The colon between a base-60 number's parts, such as 1:30, which YAML 1.1 reads.
const SEXAGESIMAL_SEPARATOR: char = ':';
/// The lowest digit a decimal number other than zero starts with.
const LOWEST_LEADING_DIGIT: char = '1';
/// The highest digit.
const HIGHEST_DIGIT: char = '9';
/// A backspace, written escaped in a quoted text.
const BACKSPACE: char = '\u{8}';
/// A form feed, written escaped in a quoted text.
const FORM_FEED: char = '\u{c}';

/// The bases of PyYAML's whole numbers besides decimal and hexadecimal, which the names crate holds, and base sixty's,
/// whose parts after the first are at most two digits.
const BINARY: u32 = 2;
const OCTAL: u32 = 8;
const SIXTY: i128 = 60;
const SIXTY_DIGITS: usize = 2;
/// A JSON text's two quotes; the last printable ASCII character, the tilde, which with those from the space on it
/// writes as themselves; and the most UTF-16 units a character takes, a surrogate pair.
const QUOTES: usize = 2;
const LAST_PRINTABLE: u32 = 0x7E;
const MOST_UTF16_UNITS: usize = 2;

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

/// Why a file is not YAML, with where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotYaml(pub String);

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

    /// A mapping of text keys to values, in the order given.
    pub fn map_of(pairs: Vec<(&str, Data)>) -> Data {
        Data::Map(
            pairs
                .into_iter()
                .map(|(key, value)| (Data::text(key), value))
                .collect(),
        )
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
        let place = pairs
            .iter()
            .position(|(found, _)| matches!(found, Data::Text(text) if text == key))?;
        Some(pairs.remove(place).1)
    }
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
            Data::Float(float) if float.is_nan() => words::NAN.into(),
            Data::Float(float) if float.is_infinite() => {
                if *float > 0.0 { words::INF } else { "-inf" }.into()
            }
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

/// Read a YAML text: one document, or nothing where the text is empty.
pub fn load(text: &str) -> Result<Data, NotYaml> {
    let mut parser = Parser::new_from_str(text);
    let mut builder = Builder::default();
    loop {
        let (event, mark) = parser
            .next_token()
            .map_err(|problem| NotYaml(problem.to_string()))?;
        match event {
            Event::StreamEnd => break,
            Event::Nothing | Event::StreamStart | Event::DocumentStart | Event::DocumentEnd => {}
            other => builder.take(other).map_err(|problem| {
                llamatron_strings::out_of_line(|| {
                    NotYaml(named(
                        errors::ERR_YAML_PROBLEM_AT_LINE,
                        &[
                            (fill::PROBLEM, (problem).into()),
                            (fill::LINE, (mark.line()).to_string().into()),
                        ],
                    ))
                })
            })?,
        }
    }
    Ok(builder.finished.unwrap_or(Data::Null))
}

/// What is being built: the open lists and mappings, each with its anchor, and the anchored values seen.
#[derive(Default)]
struct Builder {
    open: Vec<(Data, usize, Option<Data>)>,
    anchors: Vec<(usize, Data)>,
    finished: Option<Data>,
}

impl Builder {
    fn take(&mut self, event: Event) -> Result<(), String> {
        match event {
            Event::SequenceStart(anchor, _) => {
                self.open.push((Data::List(Vec::new()), anchor, None));
            }
            Event::MappingStart(anchor, _) => self.open.push((Data::Map(Vec::new()), anchor, None)),
            Event::SequenceEnd | Event::MappingEnd => {
                let (done, anchor, _) = self
                    .open
                    .pop()
                    .ok_or(errors::ERR_YAML_END_WITH_NOTHING_OPEN)?;
                self.add(done, anchor);
            }
            Event::Scalar(value, style, anchor, tag) => {
                let tagged_text = tag.as_ref().is_some_and(|tag| tag.suffix == words::STR);
                let data = if style == TScalarStyle::Plain && !tagged_text {
                    resolved(&value)
                } else {
                    Data::Text(value)
                };
                self.add(data, anchor);
            }
            Event::Alias(anchor) => {
                let found = self
                    .anchors
                    .iter()
                    .rev()
                    .find(|(id, _)| *id == anchor)
                    .map(|(_, value)| value.clone())
                    .ok_or(errors::ERR_YAML_ALIAS_TO_NO_ANCHOR)?;
                self.add(found, 0);
            }
            _ => {}
        }
        Ok(())
    }

    fn add(&mut self, value: Data, anchor: usize) {
        if anchor != 0 {
            self.anchors.push((anchor, value.clone()));
        }
        let Some((holder, _, key)) = self.open.last_mut() else {
            self.finished = Some(value);
            return;
        };
        match holder {
            Data::List(items) => items.push(value),
            Data::Map(pairs) => match key.take() {
                None => *key = Some(value),
                Some(found) => {
                    // A key given twice keeps its first place and its last value, as a Python dict does.
                    match pairs.iter_mut().find(|(existing, _)| *existing == found) {
                        Some(pair) => pair.1 = value,
                        None => pairs.push((found, value)),
                    }
                }
            },
            _ => {}
        }
    }
}

/// A plain scalar's value by PyYAML's implicit resolvers, YAML 1.1's: null, a flag, a whole number, a float, or text.
pub fn resolved(text: &str) -> Data {
    if matches!(text, "" | "~" | words::NULL | "Null" | "NULL") {
        return Data::Null;
    }
    if let Some(flag) = flag_of(text) {
        return Data::Bool(flag);
    }
    if let Some(whole) = whole_of(text) {
        return Data::Whole(whole);
    }
    if let Some(float) = float_of(text) {
        return Data::Float(float);
    }
    Data::Text(text.to_string())
}

fn flag_of(text: &str) -> Option<bool> {
    match text {
        words::YES
        | "Yes"
        | "YES"
        | words::TRUE
        | "True"
        | "TRUE"
        | words::YAML_ON
        | "On"
        | "ON" => Some(true),
        words::NO
        | "No"
        | "NO"
        | words::FALSE
        | "False"
        | "FALSE"
        | words::YAML_OFF
        | "Off"
        | "OFF" => Some(false),
        _ => None,
    }
}

fn sign_of(text: &str) -> (i128, &str) {
    match text.as_bytes().first() {
        Some(b'-') => (-1, &text[1..]),
        Some(b'+') => (1, &text[1..]),
        _ => (1, text),
    }
}

fn all(text: &str, allowed: impl Fn(char) -> bool) -> bool {
    !text.is_empty() && text.chars().all(allowed)
}

/// A whole number by PyYAML's int resolver: binary, octal after a leading 0, decimal, hexadecimal, or base 60 (`1:30`).
fn whole_of(text: &str) -> Option<i128> {
    let (sign, body) = sign_of(text);
    let digits = |part: &str, base: u32| {
        i128::from_str_radix(&part.replace(characters::DIGIT_GROUPING, ""), base).ok()
    };
    if let Some(binary) = body.strip_prefix("0b") {
        return all(binary, |digit| {
            matches!(
                digit,
                LOWEST_DIGIT | HIGHEST_BINARY_DIGIT | characters::DIGIT_GROUPING
            )
        })
        .then(|| digits(binary, BINARY))
        .flatten()
        .map(|value| sign * value);
    }
    if let Some(hexadecimal) = body.strip_prefix("0x") {
        return all(hexadecimal, |digit| {
            digit.is_ascii_hexdigit() || digit == characters::DIGIT_GROUPING
        })
        .then(|| digits(hexadecimal, HEX_RADIX))
        .flatten()
        .map(|value| sign * value);
    }
    if body == "0" {
        return Some(0);
    }
    if let Some(octal) = body.strip_prefix(OCTAL_PREFIX) {
        return all(octal, |digit| {
            matches!(
                digit,
                LOWEST_DIGIT..=HIGHEST_OCTAL_DIGIT | characters::DIGIT_GROUPING
            )
        })
        .then(|| digits(octal, OCTAL))
        .flatten()
        .map(|value| sign * value);
    }
    if body.contains(SEXAGESIMAL_SEPARATOR) {
        return base_sixty(body).map(|value| sign * value);
    }
    let first = body.chars().next()?;
    ((LOWEST_LEADING_DIGIT..=HIGHEST_DIGIT).contains(&first)
        && all(body, |digit| {
            digit.is_ascii_digit() || digit == characters::DIGIT_GROUPING
        }))
    .then(|| digits(body, DECIMAL_RADIX))
    .flatten()
    .map(|value| sign * value)
}

/// `[1-9][0-9_]*(:[0-5]?[0-9])+`, each part after the first below sixty.
fn base_sixty(body: &str) -> Option<i128> {
    let mut parts = body.split(SEXAGESIMAL_SEPARATOR);
    let first = parts.next()?;
    if !first.starts_with(|digit: char| (LOWEST_LEADING_DIGIT..=HIGHEST_DIGIT).contains(&digit))
        || !all(first, |digit| {
            digit.is_ascii_digit() || digit == characters::DIGIT_GROUPING
        })
    {
        return None;
    }
    let mut value: i128 = first.replace(characters::DIGIT_GROUPING, "").parse().ok()?;
    for part in parts {
        if part.is_empty()
            || part.len() > SIXTY_DIGITS
            || !all(part, |digit| digit.is_ascii_digit())
            || (part.len() == SIXTY_DIGITS && part.as_bytes()[0] > b'5')
        {
            return None;
        }
        value = value * SIXTY + part.parse::<i128>().ok()?;
    }
    Some(value)
}

/// A float by PyYAML's float resolver: digits with a point, an exponent only with its sign (`1.0e+3`), base 60 with a point,
/// and `.inf`, `.nan`.
fn float_of(text: &str) -> Option<f64> {
    let (sign, body) = sign_of(text);
    if matches!(body, ".inf" | ".Inf" | ".INF") {
        return Some(sign as f64 * f64::INFINITY);
    }
    if matches!(text, ".nan" | ".NaN" | ".NAN") {
        return Some(f64::NAN);
    }
    let (mantissa, exponent) =
        match body.find([characters::EXPONENT_MARK, characters::EXPONENT_MARK_CAPITAL]) {
            Some(place) => (&body[..place], Some(&body[place + 1..])),
            None => (body, None),
        };
    if let Some(exponent) = exponent {
        let (_, power) = sign_of(exponent);
        if !matches!(exponent.as_bytes().first(), Some(b'+' | b'-'))
            || !all(power, |digit| digit.is_ascii_digit())
        {
            return None;
        }
    }
    if mantissa.contains(SEXAGESIMAL_SEPARATOR) {
        let (whole, fraction) = mantissa.split_once(characters::DECIMAL_POINT)?;
        if exponent.is_some()
            || !all(fraction, |digit| {
                digit.is_ascii_digit() || digit == characters::DIGIT_GROUPING
            }) && !fraction.is_empty()
        {
            return None;
        }
        let value = base_sixty(whole)? as f64
            + format!("0.{}", fraction.replace(characters::DIGIT_GROUPING, ""))
                .parse::<f64>()
                .ok()?;
        return Some(sign as f64 * value);
    }
    let (whole, fraction) = mantissa.split_once(characters::DECIMAL_POINT)?;
    let whole_ok = whole.is_empty() && !fraction.is_empty()
        || all(whole, |digit| {
            digit.is_ascii_digit() || digit == characters::DIGIT_GROUPING
        }) && whole.starts_with(|digit: char| digit.is_ascii_digit());
    if !whole_ok
        || !fraction
            .chars()
            .all(|digit| digit.is_ascii_digit() || digit == characters::DIGIT_GROUPING)
    {
        return None;
    }
    // A float that starts with its point takes no sign in PyYAML's pattern, so -.5 is text.
    if whole.is_empty()
        && (!fraction.starts_with(|digit: char| digit.is_ascii_digit()) || body.len() != text.len())
    {
        return None;
    }
    let cleaned = format!(
        "{}{}",
        if sign < 0 { "-" } else { "" },
        body.replace(characters::DIGIT_GROUPING, "")
    );
    cleaned.parse().ok()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A small file whose keys are out of alphabetical order and whose values are quoted and unquoted.
    const ORDER_AND_QUOTING: &str = include_str!("../../tests/data/files/order_and_quoting.yml");

    #[test]
    fn a_file_loads_with_its_order_and_quoting() {
        // The file's keys, written in the order b then a, and what each holds: a list of a number, a quoted number and a
        // word, and a mapping whose c is YAML 1.1's on.
        let (first_key, second_key, inner_key, quoted, word) = ("b", "a", "c", "2", "x");
        let data = load(ORDER_AND_QUOTING).unwrap();
        let Data::Map(pairs) = &data else {
            panic!("a mapping")
        };
        assert_eq!(pairs[0].0, Data::text(first_key));
        assert_eq!(
            data.get(first_key).unwrap(),
            &Data::List(vec![Data::Whole(1), Data::text(quoted), Data::text(word)])
        );
        assert_eq!(
            data.get(second_key).unwrap().get(inner_key),
            Some(&Data::Bool(true))
        );
    }

    #[test]
    fn texts_and_floats_are_written_in_the_files_form() {
        assert_eq!(json_text("é \"x\""), "\"\\u00e9 \\\"x\\\"\"");
        let (huge, quarter) = (1e16, 0.25);
        assert_eq!(yaml_float(huge), "1.0e+16");
        assert_eq!(yaml_float(quarter), "0.25");
    }
}

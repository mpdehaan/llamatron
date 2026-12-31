// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The loading of YAML: the file's structure read by yaml-rust2, and each plain scalar's kind decided by YAML
//! 1.1's rules.

use llamatron_core::data::Data;
use llamatron_math::constants::characters;
use llamatron_math::constants::characters::{DECIMAL_RADIX, HEX_RADIX};
use llamatron_math::rational::{is_grouped_digit, Rational};
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::put;
use llamatron_strings::{errors, named};
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::TScalarStyle;

use crate::file::constants::yaml_words;
use crate::file::data::YamlError;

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

/// The bases of PyYAML's whole numbers besides decimal and hexadecimal, which the names crate holds, and base sixty's,
/// whose parts after the first are at most two digits.
const BINARY: u32 = 2;
const OCTAL: u32 = 8;
const SIXTY: i128 = 60;
const SIXTY_DIGITS: usize = 2;

/// Read a YAML text: one document, or nothing where the text is empty.
pub fn load(text: &str) -> Result<Data, YamlError> {
    let mut parser = Parser::new_from_str(text);
    let mut builder = Builder::default();
    loop {
        let (event, mark) =
            parser.next_token().map_err(|problem| YamlError(problem.to_string()))?;
        match event {
            Event::StreamEnd => break,
            Event::Nothing | Event::StreamStart | Event::DocumentStart | Event::DocumentEnd => {}
            other => builder.take(other, mark.line())?,
        }
    }
    Ok(builder.finished.unwrap_or(Data::Null))
}

/// A problem of the file's structure, with the line it stands on.
#[cold]
#[inline(never)]
fn problem_at(problem: &str, line: usize) -> YamlError {
    let fields = [(fill::PROBLEM, problem.into()), (fill::LINE, line.to_string().into())];
    YamlError(named(errors::ERR_YAML_PROBLEM_AT_LINE, &fields))
}

/// What is being built: the open lists and mappings, each with its anchor, and the anchored values seen.
#[derive(Default)]
struct Builder {
    open: Vec<(Data, usize, Option<Data>)>,
    anchors: Vec<(usize, Data)>,
    finished: Option<Data>,
}

impl Builder {
    /// Takes the next event of the file's structure, which stands on a line, or says why the structure is broken.
    fn take(&mut self, event: Event, line: usize) -> Result<(), YamlError> {
        match event {
            Event::SequenceStart(anchor, _) => {
                self.open.push((Data::List(Vec::new()), anchor, None));
            }
            Event::MappingStart(anchor, _) => self.open.push((Data::Map(Vec::new()), anchor, None)),
            Event::SequenceEnd | Event::MappingEnd => {
                let (done, anchor, _) = self
                    .open
                    .pop()
                    .ok_or_else(|| problem_at(errors::ERR_YAML_END_WITH_NOTHING_OPEN, line))?;
                self.add(done, anchor);
            }
            Event::Scalar(value, style, anchor, tag) => {
                let tagged_text = tag.as_ref().is_some_and(|tag| tag.suffix == yaml_words::STR);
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
                    .ok_or_else(|| problem_at(errors::ERR_YAML_ALIAS_TO_NO_ANCHOR, line))?;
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
                    put(pairs, found, value);
                }
            },
            _ => {}
        }
    }
}

/// A plain scalar's value by PyYAML's implicit resolvers, YAML 1.1's: null, a flag, a whole number, a float; then a
/// fraction such as 1/16, which llamatron reads as a number; or text.
pub fn resolved(text: &str) -> Data {
    if matches!(text, "" | "~" | yaml_words::NULL | "Null" | "NULL") {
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
    if let Some(fraction) = fraction_of(text) {
        return Data::fraction(fraction);
    }
    Data::Text(text.to_string())
}

/// A fraction of whole numbers in digits, such as 1/16 or -3/8, its bottom not zero; None for any other text.
fn fraction_of(text: &str) -> Option<Rational> {
    let (top, bottom) = text.split_once(characters::FRACTION_SLASH)?;
    let digits = |part: &str| all(part, |digit| digit.is_ascii_digit());
    let top_digits = top.strip_prefix(characters::MINUS_SIGN).unwrap_or(top);
    (digits(top_digits) && digits(bottom)).then(|| Rational::parse(text).ok()).flatten()
}

fn flag_of(text: &str) -> Option<bool> {
    match text {
        yaml_words::YES
        | "Yes"
        | "YES"
        | yaml_words::TRUE
        | "True"
        | "TRUE"
        | yaml_words::YAML_ON
        | "On"
        | "ON" => Some(true),
        yaml_words::NO
        | "No"
        | "NO"
        | yaml_words::FALSE
        | "False"
        | "FALSE"
        | yaml_words::YAML_OFF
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
            matches!(digit, LOWEST_DIGIT | HIGHEST_BINARY_DIGIT | characters::DIGIT_GROUPING)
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
            matches!(digit, LOWEST_DIGIT..=HIGHEST_OCTAL_DIGIT | characters::DIGIT_GROUPING)
        })
        .then(|| digits(octal, OCTAL))
        .flatten()
        .map(|value| sign * value);
    }
    if body.contains(SEXAGESIMAL_SEPARATOR) {
        return base_sixty(body).map(|value| sign * value);
    }
    let first = body.chars().next()?;
    ((LOWEST_LEADING_DIGIT..=HIGHEST_DIGIT).contains(&first) && all(body, is_grouped_digit))
        .then(|| digits(body, DECIMAL_RADIX))
        .flatten()
        .map(|value| sign * value)
}

/// `[1-9][0-9_]*(:[0-5]?[0-9])+`, each part after the first below sixty; None where 128 bits do not hold the number.
fn base_sixty(body: &str) -> Option<i128> {
    let mut parts = body.split(SEXAGESIMAL_SEPARATOR);
    let first = parts.next()?;
    if !first.starts_with(|digit: char| (LOWEST_LEADING_DIGIT..=HIGHEST_DIGIT).contains(&digit))
        || !all(first, is_grouped_digit)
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
        value = value.checked_mul(SIXTY)?.checked_add(part.parse().ok()?)?;
    }
    Some(value)
}

/// A float by PyYAML's float resolver: digits with a point, an exponent only with its sign (`1.0e+3`), base 60 with a point,
/// and `.inf`, `.nan`.
fn float_of(text: &str) -> Option<f64> {
    let (sign, body) = sign_of(text);
    if let Some(special) = special_float(text, body, sign) {
        return Some(special);
    }
    let (mantissa, exponent) = split_exponent(body)?;
    if mantissa.contains(SEXAGESIMAL_SEPARATOR) {
        return if exponent.is_some() { None } else { base_sixty_float(mantissa, sign) };
    }
    decimal_float(text, body, mantissa, sign)
}

/// PyYAML's infinities, by the text after its sign, and its not-a-numbers, by the whole text, which takes no sign.
fn special_float(text: &str, body: &str, sign: i128) -> Option<f64> {
    if matches!(body, ".inf" | ".Inf" | ".INF") {
        return Some(sign as f64 * f64::INFINITY);
    }
    matches!(text, ".nan" | ".NaN" | ".NAN").then_some(f64::NAN)
}

/// A float's mantissa and its exponent where it has one, or None where the exponent lacks its sign or holds anything but
/// digits after it.
fn split_exponent(body: &str) -> Option<(&str, Option<&str>)> {
    let Some(place) = body.find([characters::EXPONENT_MARK, characters::EXPONENT_MARK_CAPITAL])
    else {
        return Some((body, None));
    };
    let exponent = &body[place + 1..];
    let (_, power) = sign_of(exponent);
    let is_signed = matches!(exponent.as_bytes().first(), Some(b'+' | b'-'));
    (is_signed && all(power, |digit| digit.is_ascii_digit()))
        .then_some((&body[..place], Some(exponent)))
}

/// A base 60 float with its point, such as 1:30.5, with its sign.
fn base_sixty_float(mantissa: &str, sign: i128) -> Option<f64> {
    let (whole, fraction) = mantissa.split_once(characters::DECIMAL_POINT)?;
    if !all(fraction, is_grouped_digit) && !fraction.is_empty() {
        return None;
    }
    let value = base_sixty(whole)? as f64
        + format!("0.{}", fraction.replace(characters::DIGIT_GROUPING, "")).parse::<f64>().ok()?;
    Some(sign as f64 * value)
}

/// A float written in digits with its point, its digits grouped by underscores or not.
fn decimal_float(text: &str, body: &str, mantissa: &str, sign: i128) -> Option<f64> {
    let (whole, fraction) = mantissa.split_once(characters::DECIMAL_POINT)?;
    let whole_ok = whole.is_empty() && !fraction.is_empty()
        || all(whole, is_grouped_digit) && whole.starts_with(|digit: char| digit.is_ascii_digit());
    if !whole_ok || !fraction.chars().all(is_grouped_digit) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A small file whose keys are out of alphabetical order and whose values are quoted and unquoted.
    const ORDER_AND_QUOTING: &str =
        include_str!("../../../../tests_sets/data/reading/order_and_quoting.yml");

    #[test]
    fn a_file_loads_with_its_order_and_quoting() {
        // The file's keys, written in the order b then a, and what each holds: a list of a number, a quoted number and a
        // word, and a mapping whose c is YAML 1.1's on.
        let (first_key, second_key, inner_key, quoted, word) = ("b", "a", "c", "2", "x");
        let data = load(ORDER_AND_QUOTING).unwrap();
        let Data::Map(pairs) = &data else { panic!("a mapping") };
        assert_eq!(pairs[0].0, Data::text(first_key));
        assert_eq!(
            data.get(first_key).unwrap(),
            &Data::List(vec![Data::Whole(1), Data::text(quoted), Data::text(word)])
        );
        assert_eq!(data.get(second_key).unwrap().get(inner_key), Some(&Data::Bool(true)));
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Filling a text's template as Python's str.format fills it, so that llamatron shows every message character for
//! character as llamatron does: `{name}` and `{}` fields, `!r` for a value's repr, and the format specifications the texts
//! use: a fill character and alignment (`<`, `>`, `^`) with a width that may itself be a field (`{name:<{width}}`), a `+`
//! sign, zero padding (`02`), `d`, and a float's places (`.1f`); `{{` and `}}` for braces.

use std::fmt::Write;

use llamatron_math::Rational;

use crate::characters;
use crate::characters::FIRST_PRINTABLE;
use crate::utils::pairs::lookup;

/// The brace that opens a template's field, doubled where it stands for itself.
pub const FIELD_OPENING: char = '{';
/// The brace that closes a template's field, doubled where it stands for itself.
const FIELD_CLOSING: char = '}';
/// The colon between a field's name and its format.
const SPEC_SEPARATOR: char = ':';
/// The mark before a field's conversion, such as !r.
const CONVERSION_MARK: char = '!';
/// The format's alignments: left, right, centered, and padded after the sign.
const ALIGN_LEFT: char = '<';
const ALIGN_RIGHT: char = '>';
const ALIGN_CENTER: char = '^';
const ALIGN_AFTER_SIGN: char = '=';
/// The format's sign choices: always a sign, a sign on negatives alone, and a space for a positive sign.
const SIGN_ALWAYS: char = '+';
const SIGN_NEGATIVE: char = '-';
const SIGN_SPACE: char = ' ';
const ZERO_PADDING: char = '0';
/// The point before a format's count of decimal places.
const PRECISION_MARK: char = '.';
/// The format type of a number with a fixed count of decimal places.
const FIXED_POINT: char = 'f';

/// A repr's two quotes; the delete character, which a repr writes as an escape, as it does those before the first
/// printable one; and the room a filled template is given beyond its own length.
const QUOTES: usize = 2;
const DELETE: u32 = 0x7F;
const ROOM_FOR_VALUES: usize = 16;
/// A format spec's fill character and alignment, two characters.
const FILL_AND_ALIGN: usize = 2;

/// A value a template is filled with.
#[derive(Clone, Debug, PartialEq)]
pub enum TemplateValue {
    Text(String),
    Whole(i64),
    Float(f64),
    /// A value of another kind, written as str() and repr() write it, such as a list or None.
    Shown {
        shown: String,
        repr: String,
    },
}

impl From<&str> for TemplateValue {
    fn from(text: &str) -> TemplateValue {
        TemplateValue::Text(text.to_string())
    }
}

impl From<String> for TemplateValue {
    fn from(text: String) -> TemplateValue {
        TemplateValue::Text(text)
    }
}

impl From<i64> for TemplateValue {
    fn from(whole: i64) -> TemplateValue {
        TemplateValue::Whole(whole)
    }
}

impl From<usize> for TemplateValue {
    fn from(whole: usize) -> TemplateValue {
        TemplateValue::Whole(whole as i64)
    }
}

impl From<i32> for TemplateValue {
    fn from(whole: i32) -> TemplateValue {
        TemplateValue::Whole(whole as i64)
    }
}

impl From<f64> for TemplateValue {
    fn from(float: f64) -> TemplateValue {
        TemplateValue::Float(float)
    }
}

/// An exact number as a whole number where it is one, else as its decimal: 15, 7.5.
impl From<Rational> for TemplateValue {
    fn from(exact: Rational) -> TemplateValue {
        match i64::try_from(exact.numerator()) {
            Ok(whole) if exact.is_whole() => TemplateValue::Whole(whole),
            _ => TemplateValue::Float(exact.to_float()),
        }
    }
}

impl TemplateValue {
    /// The value as str() writes it.
    fn shown(&self) -> String {
        match self {
            TemplateValue::Text(text) => text.clone(),
            TemplateValue::Whole(whole) => whole.to_string(),
            TemplateValue::Float(float) => shortest_float(*float),
            TemplateValue::Shown { shown, .. } => shown.clone(),
        }
    }

    /// The value as repr() writes it.
    fn repr(&self) -> String {
        match self {
            TemplateValue::Text(text) => single_quoted(text),
            TemplateValue::Shown { repr, .. } => repr.clone(),
            _ => self.shown(),
        }
    }
}

/// A float as Python's str writes it: the shortest text that reads back exactly, with a point, and Python's exponent form.
pub use llamatron_math::number::shortest_float_text as shortest_float;

/// A text as Python's repr writes it: in single quotes, or double where it holds a single quote and no double.
pub fn single_quoted(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut written = String::with_capacity(text.len() + QUOTES);
    written.push(quote);
    for character in text.chars() {
        match character {
            '\\' => written.push_str("\\\\"),
            characters::NEWLINE => written.push_str("\\n"),
            characters::CARRIAGE_RETURN => written.push_str("\\r"),
            characters::TAB => written.push_str("\\t"),
            _ if character == quote => {
                written.push('\\');
                written.push(character);
            }
            _ if (character as u32) < FIRST_PRINTABLE || character as u32 == DELETE => {
                let _ = write!(written, "\\x{:02x}", character as u32);
            }
            _ => written.push(character),
        }
    }
    written.push(quote);
    written
}

/// Fill a template with named values and positional ones, as str.format does; a field with no value is left as written,
/// so that a missing value shows rather than crashes.
pub fn fill(
    template: &str,
    named: &[(&str, TemplateValue)],
    positional: &[TemplateValue],
) -> String {
    let mut out = String::with_capacity(template.len() + ROOM_FOR_VALUES);
    let mut characters = template.chars().peekable();
    let mut next_positional = 0;
    while let Some(character) = characters.next() {
        match character {
            FIELD_OPENING if characters.peek() == Some(&FIELD_OPENING) => {
                characters.next();
                out.push(FIELD_OPENING);
            }
            FIELD_CLOSING if characters.peek() == Some(&FIELD_CLOSING) => {
                characters.next();
                out.push(FIELD_CLOSING);
            }
            FIELD_OPENING => {
                let field = read_field(&mut characters);
                out.push_str(&filled_field(&field, named, positional, &mut next_positional));
            }
            _ => out.push(character),
        }
    }
    out
}

/// Fill a template with named values alone.
pub fn named(template: &str, named: &[(&str, TemplateValue)]) -> String {
    fill(template, named, &[])
}

/// A template in two, the second starting after its first field of a name; all of it first where it has no such field.
pub(crate) fn split_after<'a>(template: &'a str, name: &str) -> (&'a str, &'a str) {
    let mut characters = template.chars().peekable();
    while let Some(character) = characters.next() {
        let is_field =
            character == FIELD_OPENING && characters.next_if_eq(&FIELD_OPENING).is_none();
        if is_field && FieldParts::new(&read_field(&mut characters)).name == name {
            let after: usize = characters.map(char::len_utf8).sum();
            return template.split_at(template.len() - after);
        }
    }
    (template, "")
}

/// What is written between a field's braces: the name of its value, how the value is written, such as "r" for its
/// repr, and the specification of its format.
struct FieldParts<'a> {
    name: &'a str,
    conversion: &'a str,
    spec: &'a str,
}

impl FieldParts<'_> {
    fn new(field: &str) -> FieldParts<'_> {
        let (head, spec) = field.split_once(SPEC_SEPARATOR).unwrap_or((field, ""));
        let (name, conversion) = head.split_once(CONVERSION_MARK).unwrap_or((head, ""));
        FieldParts { name, conversion, spec }
    }
}

/// The text of one field up to its closing brace, nested braces of a width included.
fn read_field(characters: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut field = String::new();
    let mut depth = 0;
    for character in characters.by_ref() {
        match character {
            FIELD_OPENING => depth += 1,
            FIELD_CLOSING if depth == 0 => break,
            FIELD_CLOSING => depth -= 1,
            _ => {}
        }
        field.push(character);
    }
    field
}

/// The value a template's field names: the next positional value for an empty name, the one at a place for a
/// number, otherwise the named one.
fn field_value(
    name: &str,
    named: &[(&str, TemplateValue)],
    positional: &[TemplateValue],
    next_positional: &mut usize,
) -> Option<TemplateValue> {
    if name.is_empty() {
        let value = positional.get(*next_positional).cloned();
        *next_positional += 1;
        return value;
    }
    if let Ok(place) = Rational::parse_whole::<usize>(name) {
        return positional.get(place).cloned();
    }
    lookup(named, &name).cloned()
}

fn filled_field(
    field: &str,
    named: &[(&str, TemplateValue)],
    positional: &[TemplateValue],
    next_positional: &mut usize,
) -> String {
    let FieldParts { name, conversion, spec } = FieldParts::new(field);
    let Some(value) = field_value(name, named, positional, next_positional) else {
        return format!("{{{field}}}");
    };
    let spec = fill(spec, named, positional);
    if conversion == crate::text::label_keys::R {
        return formatted(&TemplateValue::Text(value.repr()), &spec);
    }
    formatted(&value, &spec)
}

/// A value by a format specification: [[fill]align][sign][0][width][.precision][type].
fn formatted(value: &TemplateValue, spec: &str) -> String {
    if spec.is_empty() {
        return value.shown();
    }
    let characters: Vec<char> = spec.chars().collect();
    let (mut fill_character, mut align, mut place) = fill_and_align(&characters);
    let mut sign = None;
    if place < characters.len()
        && matches!(characters[place], SIGN_ALWAYS | SIGN_NEGATIVE | SIGN_SPACE)
    {
        sign = Some(characters[place]);
        place += 1;
    }
    if place < characters.len() && characters[place] == ZERO_PADDING && align.is_none() {
        fill_character = ZERO_PADDING;
        align = Some(ALIGN_AFTER_SIGN);
        place += 1;
    }
    let digits = digits_from(&characters[place..]);
    place += digits.len();
    let width: usize = Rational::parse_whole(&digits).unwrap_or(0);
    let mut precision = None;
    if place < characters.len() && characters[place] == PRECISION_MARK {
        let places = digits_from(&characters[place + 1..]);
        place += 1 + places.len();
        precision = Rational::parse_whole::<usize>(&places).ok();
    }
    let kind = characters.get(place).copied();
    let body = unsigned_text(value, kind, precision);
    let numeric = !matches!(value, TemplateValue::Text(_));
    let align = align.unwrap_or(if numeric { ALIGN_RIGHT } else { ALIGN_LEFT });
    let padding = Padding { width, fill_character, align };
    padding.around(sign_text(value, sign), &body)
}

/// A spec's fill character and alignment at its start, with how many characters they take: a fill is written only
/// before an alignment, and is a space where none is.
fn fill_and_align(characters: &[char]) -> (char, Option<char>, usize) {
    let is_align = |character: char| {
        matches!(character, ALIGN_LEFT | ALIGN_RIGHT | ALIGN_CENTER | ALIGN_AFTER_SIGN)
    };
    if characters.len() >= FILL_AND_ALIGN && is_align(characters[1]) {
        return (characters[0], Some(characters[1]), FILL_AND_ALIGN);
    }
    match characters.first() {
        Some(&align) if is_align(align) => (' ', Some(align), 1),
        _ => (' ', None, 0),
    }
}

/// The digits a spec's characters start with.
fn digits_from(characters: &[char]) -> String {
    characters.iter().take_while(|character| character.is_ascii_digit()).collect()
}

/// A value's text without its sign: a number's size, to the places a precision gives, or a text as it is. A whole
/// number takes a precision only where the spec's kind is fixed point.
fn unsigned_text(value: &TemplateValue, kind: Option<char>, precision: Option<usize>) -> String {
    match value {
        TemplateValue::Float(float) => match precision {
            Some(places) => format!("{:.*}", places, float.abs()),
            None => shortest_float(float.abs()),
        },
        TemplateValue::Whole(whole) => match precision {
            Some(places) if kind == Some(FIXED_POINT) => {
                format!("{:.*}", places, (*whole as f64).abs())
            }
            _ => whole.unsigned_abs().to_string(),
        },
        TemplateValue::Text(text) => text.clone(),
        TemplateValue::Shown { shown, .. } => shown.clone(),
    }
}

/// The sign a value is shown with: a negative number's minus, or what the spec's sign asks of any other value.
fn sign_text(value: &TemplateValue, sign: Option<char>) -> &'static str {
    let is_negative = match value {
        TemplateValue::Whole(whole) => *whole < 0,
        TemplateValue::Float(float) => *float < 0.0,
        TemplateValue::Text(_) | TemplateValue::Shown { .. } => false,
    };
    if is_negative {
        return "-";
    }
    match sign {
        Some(SIGN_ALWAYS) => "+",
        Some(SIGN_SPACE) => " ",
        _ => "",
    }
}

/// The padding a format spec asks for: the width to fill, the character to fill it with, and where the value stands.
struct Padding {
    width: usize,
    fill_character: char,
    align: char,
}

impl Padding {
    /// A value's sign and body padded out to the width, or as they are where they already fill it.
    fn around(&self, sign: &str, body: &str) -> String {
        let length = sign.chars().count() + body.chars().count();
        if length >= self.width {
            return format!("{sign}{body}");
        }
        let room = self.width - length;
        let before = room / 2;
        match self.align {
            ALIGN_LEFT => format!("{sign}{body}{}", self.fill(room)),
            ALIGN_CENTER => {
                format!("{}{sign}{body}{}", self.fill(before), self.fill(room - before))
            }
            ALIGN_AFTER_SIGN => format!("{sign}{}{body}", self.fill(room)),
            _ => format!("{}{sign}{body}", self.fill(room)),
        }
    }

    /// The fill character repeated.
    fn fill(&self, count: usize) -> String {
        self.fill_character.to_string().repeat(count)
    }
}

/// Build what a rare failure reports out of the way of the code around it: marked cold and never inlined, so that
/// writing a message on a per-note path leaves that path as small, and as fast, as it is without one.
#[cold]
#[inline(never)]
pub fn out_of_line<T>(build: impl FnOnce() -> T) -> T {
    build()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every expected text here is what CPython printed for the same template and values.

    /// A named field takes its value, and !r its repr.
    #[test]
    fn a_named_field_takes_its_value_or_its_repr() {
        let (name, value, pattern, note) = ("name", "value", "tune", "C#");
        assert_eq!(
            named("no pattern called ({name})", &[(name, pattern.into())]),
            "no pattern called (tune)"
        );
        assert_eq!(
            named("expected a Note, got {value!r}", &[(value, note.into())]),
            "expected a Note, got 'C#'"
        );
    }

    /// A spec pads, signs, zero-fills, rounds and aligns as str.format does, a width given by another field included.
    #[test]
    fn a_field_is_padded_signed_and_rounded_by_its_spec() {
        let (name, width, text, narrow) = ("name", "width", "ab", 5);
        assert_eq!(
            named("{name:<{width}}|", &[(name, text.into()), (width, narrow.into())]),
            "ab   |"
        );
        let (n, m, f, x) = ("n", "m", "f", "x");
        let (signed, zero_filled, rounded) = (3, 7, 2.25);
        assert_eq!(
            named(
                "{n:+d} {m:02} {f:.1f} {x:>4}",
                &[
                    (n, signed.into()),
                    (m, zero_filled.into()),
                    (f, rounded.into()),
                    (x, text.into())
                ]
            ),
            "+3 07 2.2   ab"
        );
        let (v, w, rounded_away, padded) = ("v", "w", -0.005, -3);
        assert_eq!(
            named("{v:.2f}|{w:>7}", &[(v, rounded_away.into()), (w, padded.into())]),
            "-0.01|     -3"
        );
        let (title, heading, wide) = ("title", " Hi ", 10);
        assert_eq!(
            named("{title:═^{width}}", &[(title, heading.into()), (width, wide.into())]),
            "═══ Hi ═══"
        );
    }

    /// Positional fields take their values in order, and doubled braces stand for themselves.
    #[test]
    fn positional_fields_fill_in_order_and_doubled_braces_stay() {
        let (first, second) = ("a", "b");
        assert_eq!(
            fill("{} and {}, {{braces}}", &[], &[first.into(), second.into()]),
            "a and b, {braces}"
        );
    }

    /// A text is written as Python's repr writes it.
    #[test]
    fn a_text_reads_as_it_is_written() {
        assert_eq!(single_quoted("it's"), "\"it's\"");
    }
}

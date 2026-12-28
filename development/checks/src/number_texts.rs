// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a text is a number written as text, with or without a sign and a unit, such as `30%`, `-6 dB`, `440 Hz` or
//! `+3`: a value stored as the text it is shown as (.claude/core/CODE.md, "Shape and names"); and whether a text is a
//! whole number's digits alone.

use crate::rust_names;

/// The signs a number may start with: plus, the hyphen, the minus sign and plus-or-minus.
const SIGNS: [char; 4] = ['+', '-', '\u{2212}', '\u{b1}'];
/// The mark between a number's whole part and its fraction, and the space that may come before its unit.
const DECIMAL_MARK: char = '.';
const UNIT_SPACE: char = ' ';
/// The unit that is a mark rather than a word.
const PERCENT: char = '%';
/// The digit a whole part of more than one digit never starts with, where it is a number.
const ZERO: char = '0';
/// The prefixes that start a whole number written in binary, octal or hexadecimal, which are no number themselves.
const RADIX_PREFIXES: [&str; 3] = ["0b", "0o", "0x"];

/// Whether a text is, whole, a number: digits with a fraction or none, a sign before them or none, and a unit after
/// them or none (a percent sign, or one word of letters, a space before it or none). A radix prefix such as `0x` is no
/// number, nor are digits whose whole part starts with a zero and goes on, such as a class's hexadecimal identifier.
pub(crate) fn is_number_text(text: &str) -> bool {
    if RADIX_PREFIXES.contains(&text) {
        return false;
    }
    let unsigned = text.strip_prefix(SIGNS).unwrap_or(text);
    let Some(unit) = after_digits(unsigned) else {
        return false;
    };
    let unit = unit.strip_prefix(UNIT_SPACE).unwrap_or(unit);
    is_unit(unit) || unit.is_empty() && !unsigned.ends_with(UNIT_SPACE)
}

/// Whether a text is a whole number's digits alone, with no sign or unit, such as `4`.
pub(crate) fn is_whole_text(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|mark| mark.is_ascii_digit())
}

/// What follows a number's digits and their fraction, where the text starts with digits written as a number is.
fn after_digits(text: &str) -> Option<&str> {
    let whole = text.trim_start_matches(|mark: char| mark.is_ascii_digit());
    let digits = text.len() - whole.len();
    if digits == 0 || digits > 1 && text.starts_with(ZERO) {
        return None;
    }
    let Some(fraction) = whole.strip_prefix(DECIMAL_MARK) else {
        return Some(whole);
    };
    let rest = fraction.trim_start_matches(|mark: char| mark.is_ascii_digit());
    (rest.len() < fraction.len()).then_some(rest)
}

/// Whether a text is a unit: the percent sign, or one word of letters but an ordinal's ending, since `2nd` or `5th` is
/// the name of a place, such as a harmonic or an interval, rather than a number with a unit, and a license's family,
/// since `0BSD` is the name of a license.
fn is_unit(text: &str) -> bool {
    let is_word = !text.is_empty() && text.chars().all(char::is_alphabetic);
    let ends_a_name =
        rust_names::ORDINAL_ENDINGS.contains(&text) || text == rust_names::LICENSE_FAMILY;
    text == PERCENT.to_string() || is_word && !ends_a_name
}

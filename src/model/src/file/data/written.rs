// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value written out: for a message, as the recorded answers write it, as YAML, and a text or a float in the
//! file's own form.

use llamatron_math::constants::characters::{DECIMAL_POINT, EXPONENT_MARK};
use llamatron_math::number::shortest_float_text;
use llamatron_strings::characters;
use llamatron_strings::characters::FIRST_PRINTABLE;

/// A backspace, written escaped in a quoted text.
const BACKSPACE: char = '\u{8}';

/// A form feed, written escaped in a quoted text.
const FORM_FEED: char = '\u{c}';

/// A JSON text's two quotes; the last printable ASCII character, the tilde, which with those from the space on it
/// writes as themselves; and the most UTF-16 units a character takes, a surrogate pair.
const QUOTES: usize = 2;
const LAST_PRINTABLE: u32 = 0x7E;
const MOST_UTF16_UNITS: usize = 2;

/// A text as Python's json.dumps writes it: in double quotes, every character beyond ASCII as \u escapes.
pub(crate) fn json_text(text: &str) -> String {
    let mut written = String::with_capacity(text.len() + QUOTES);
    written.push('"');
    for character in text.chars() {
        match character {
            '"' => written.push_str("\\\""),
            '\\' => written.push_str("\\\\"),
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
    written.push('"');
    written
}

/// A float as PyYAML's safe_dump writes it: Python's repr in lower case, `.0` put before an exponent with no point, and
/// `.inf`, `-.inf`, `.nan`.
pub(crate) fn yaml_float(value: f64) -> String {
    if value.is_nan() {
        return ".nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { ".inf" } else { "-.inf" }.to_string();
    }
    let text = shortest_float_text(value).to_lowercase();
    if !text.contains(DECIMAL_POINT) && text.contains(EXPONENT_MARK) {
        return text.replacen(EXPONENT_MARK, ".0e", 1);
    }
    text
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

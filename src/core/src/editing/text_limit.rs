// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a text a person types or pastes may hold, on one line or on several: at most so many characters, none of them
//! invisible.

use std::ops::RangeInclusive;

use llamatron_strings::characters::NEWLINE;

use crate::editing::control::ControlKind;

/// The most characters of a text of one line, and of one of several, where its field declares no limit of its own.
const LONGEST_LINE: u32 = 60;
const LONGEST_LINES: u32 = 2000;

/// The characters that show nothing beside the control characters: the soft hyphen, the marks of a text's direction,
/// the spaces of no width, and the line breaks no keyboard types. The characters that join their neighbors into one
/// sign, as in some scripts and pictures, are none of them.
const INVISIBLE: [RangeInclusive<char>; 8] = [
    '\u{ad}'..='\u{ad}',
    '\u{61c}'..='\u{61c}',
    '\u{180e}'..='\u{180e}',
    '\u{200b}'..='\u{200b}',
    '\u{200e}'..='\u{200f}',
    '\u{2028}'..='\u{202e}',
    '\u{2060}'..='\u{206f}',
    '\u{feff}'..='\u{feff}',
];

/// Whether a text has one line, or several with their line breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextLines {
    One,
    Several,
}

/// The lines and the most characters of a text typed or pasted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextLimit {
    lines: TextLines,
    longest: u32,
}

impl TextLimit {
    /// A text of one line whose field declares no limit of its own.
    pub const ONE_LINE: TextLimit = TextLimit { lines: TextLines::One, longest: LONGEST_LINE };
    /// A text of several lines whose field declares no limit of its own.
    const SEVERAL_LINES: TextLimit =
        TextLimit { lines: TextLines::Several, longest: LONGEST_LINES };

    /// The limit of a text typed in a control: several lines in an area, one line in any other.
    pub(crate) fn from_control(control: ControlKind) -> TextLimit {
        match control.typing_area() {
            Some(_) => TextLimit::SEVERAL_LINES,
            None => TextLimit::ONE_LINE,
        }
    }

    /// The limit, at most so many characters, such as a name's.
    pub const fn at_most(self, longest: u32) -> TextLimit {
        TextLimit { longest, ..self }
    }

    /// The most characters.
    pub fn longest(self) -> u32 {
        self.longest
    }

    /// A text typed or pasted, its invisible characters taken out and the rest cut to the most characters.
    pub fn fit(self, text: &str) -> String {
        text.chars()
            .filter(|character| self.takes(*character))
            .take(self.longest as usize)
            .collect()
    }

    /// Whether a character is taken: every visible one, and a line break in a text of several lines.
    fn takes(self, character: char) -> bool {
        match character {
            NEWLINE => self.lines == TextLines::Several,
            _ => !is_invisible(character),
        }
    }
}

/// Whether a character shows nothing.
fn is_invisible(character: char) -> bool {
    character.is_control() || INVISIBLE.iter().any(|range| range.contains(&character))
}

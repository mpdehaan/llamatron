// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The bases digits are read and written in: decimal, and hexadecimal, as a color or a character's escape writes it.
pub const DECIMAL_RADIX: u32 = 10;
pub const HEX_RADIX: u32 = 16;
/// The first character a JSON or Python repr writes as itself, the space; those before it are written as escapes.
pub const FIRST_PRINTABLE: u32 = 0x20;
/// The blank between words, and a cell with nothing drawn in it.
pub const SPACE: char = ' ';
/// The end of a line of text.
pub const NEWLINE: char = '\n';
/// The end of a line of text as some systems write it, before the newline.
pub const CARRIAGE_RETURN: char = '\r';
/// The separator between a line's fields in a table of text, and a tab in text.
pub const TAB: char = '\t';
/// What joins the words of a name in a file, such as `harmonic_minor`, shown on screen as a space.
pub const WORD_JOINER: char = '_';
/// The dash between a name and the number that tells copies apart, such as `pattern-2`.
pub const NAME_DASH: char = '-';
/// The separator between the items of a list written on one line.
pub const LIST_SEPARATOR: char = ',';
/// The point between a number's whole part and its fraction.
pub const DECIMAL_POINT: char = '.';
/// The mark before a number's power of ten, such as the e of 1.5e3, and the same mark in capitals.
pub const EXPONENT_MARK: char = 'e';
pub const EXPONENT_MARK_CAPITAL: char = 'E';
/// A number's signs.
pub const MINUS_SIGN: char = '-';
pub const PLUS_SIGN: char = '+';
/// A zero after a fraction's last significant digit, left off a number written out.
pub const TRAILING_ZERO: char = '0';
/// The underscore a number may group its digits with, such as 1_000.
pub const DIGIT_GROUPING: char = '_';
/// The slash between a fraction's top and bottom, such as 1/16, and between a time signature's numbers.
pub const FRACTION_SLASH: char = '/';
/// The colon between a ratio's two numbers, such as 3:2.
pub const RATIO_SEPARATOR: char = ':';
/// The point between a version's numbers, such as 1.1.592.
pub const VERSION_SEPARATOR: char = '.';
/// The dash between a date's year, month and day.
pub const DATE_SEPARATOR: char = '-';
/// The slash between a path's folders, and the mark of the home folder at a path's start.
pub const PATH_SEPARATOR: char = '/';
pub const HOME_MARK: char = '~';
/// The marks of quoted text and of an escaped character.
pub const QUOTE: char = '"';
pub const APOSTROPHE: char = '\'';
pub const BACKSLASH: char = '\\';
/// A list's brackets in text.
pub const OPENING_BRACKET: char = '[';
pub const CLOSING_BRACKET: char = ']';
/// A mapping's braces in text.
pub const OPENING_BRACE: char = '{';
pub const CLOSING_BRACE: char = '}';
/// The parentheses around a name in text, and around a color's numbers, such as rgb(1,2,3).
pub const OPENING_PARENTHESIS: char = '(';
pub const CLOSING_PARENTHESIS: char = ')';
/// The mark before a color written in hexadecimal, such as #ff8800.
pub const HEX_COLOR_MARK: char = '#';
/// The mark at the end of a text cut short to fit.
pub const ELLIPSIS: char = '…';
/// The b of a flat root, such as Bb.
pub const FLAT_MARK: char = 'b';

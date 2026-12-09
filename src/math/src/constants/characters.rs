// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The bases digits are read and written in: decimal, and hexadecimal, as a color or a character's escape writes it.
pub const DECIMAL_RADIX: u32 = 10;
pub const HEX_RADIX: u32 = 16;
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

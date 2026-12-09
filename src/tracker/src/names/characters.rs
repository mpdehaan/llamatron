// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The dash between a date's year, month and day.
pub const DATE_SEPARATOR: char = '-';
pub const HOME_MARK: char = '~';
/// The mark before a color written in hexadecimal, such as #ff8800.
pub const HEX_COLOR_MARK: char = '#';
/// The mark at the end of a text cut short to fit.
pub const ELLIPSIS: char = '…';

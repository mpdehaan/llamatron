// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The first character a JSON or Python repr writes as itself, the space; those before it are written as escapes.
pub const FIRST_PRINTABLE: u32 = 0x20;
/// The end of a line of text.
pub const NEWLINE: char = '\n';
/// The end of a line of text as some systems write it, before the newline.
pub const CARRIAGE_RETURN: char = '\r';
/// The separator between a line's fields in a table of text, and a tab in text.
pub const TAB: char = '\t';

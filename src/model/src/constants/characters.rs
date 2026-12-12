// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The dash between a name and the number that tells copies apart, such as `pattern-2`.
pub(crate) const NAME_DASH: char = '-';
/// What joins the words of a name in a file, such as `harmonic_minor`, shown on screen as a space.
pub const WORD_JOINER: char = '_';
/// The point between a version's numbers, such as 1.1.592.
pub(crate) const VERSION_SEPARATOR: char = '.';

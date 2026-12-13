// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The single characters the program reads and writes in many places, each named for what it means. Two meanings that
//! share a character are two constants, such as the underscore between a name's words and the one a number groups its
//! digits with.

/// The colon between a ratio's two numbers, such as 3:2.
pub(crate) const RATIO_SEPARATOR: char = ':';

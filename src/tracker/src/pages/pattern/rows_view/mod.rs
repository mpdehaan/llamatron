// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a pattern's steps view, which bind the acts the session makes of its rows.

mod keys;

pub(crate) use self::keys::{row_edit, row_keys, RowKeyPress};

const DIGIT_KEYS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

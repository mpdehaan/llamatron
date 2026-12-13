// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the rows view shows that are keyed by the set file's words: each row's marks for its cells' values.

use llamatron_model::file::constants::file_format;

pub(super) static MSG_CELL_MARKS: &[(&str, &[(&str, &str)])] = &[(
    file_format::PatternRowWords::DOUBLE,
    &[
        (file_format::DoublingWords::LOW_UP, "L+8"),
        (file_format::DoublingWords::ALL_UP, "A+8"),
        (file_format::DoublingWords::ALL_DOWN, "A-8"),
        (file_format::DoublingWords::TOP_DOWN, "T-8"),
    ],
)];

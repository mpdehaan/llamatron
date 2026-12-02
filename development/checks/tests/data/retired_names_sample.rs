// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the retired-names check's test: each line the check must report carries the mark `flagged`.

/// A float as the Python program wrote it. // flagged
fn python_float(value: f64) -> String { // flagged
    // As Python's str() writes a float, the shortest text that reads back.
    format!("{value}")
}

// Read from model/file/safe_yaml.py once. // flagged
// The diagram comes from development/scripts/make_diagrams.py.
fn shortest(value: f64) -> String {
    python_float(value) // flagged
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The second of the type-names check's samples, beside `type_names_sample.rs`: each line the check must report
//! carries the mark `flagged`.

/// A trait of the name the first sample gives a struct.
pub trait Shared {} // flagged

/// A name declared once, though the first sample gives it to an alias.
pub struct Hidden;

#[cfg(test)]
mod tests {
    /// Test code is counted too.
    enum Inner { // flagged
        Only,
    }
}

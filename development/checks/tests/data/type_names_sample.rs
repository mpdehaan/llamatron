// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the type-names check's test, one of a pair with `type_names_other.rs`: each line the check must
//! report carries the mark `flagged`.

/// A name the other sample declares too.
pub struct Shared { // flagged
    pub length: u32,
}

/// A name declared once.
pub enum Alone {
    One,
}

/// An alias, which is not counted, of the name the other sample's test module declares.
pub type Hidden = Alone;

fn holder() {
    /// A struct in a function body, declared again in the other sample.
    struct Inner; // flagged
}

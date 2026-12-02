// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A second file of the sample key table, as another area's: the line marked `flagged` writes again a binding the first
//! file's widget class already writes, and no other line does.

/// A page of another area that copies the first file's widget's key, and writes one of its own.
pub mod OtherAreaPage {
    pub static UP_AND_DOWN: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE); // flagged
    pub static OPEN: Binding = Binding::one(keys::O, KeyName::O, What::OPEN);
    pub static IN_HELP: &[&Binding] = &[&UP_AND_DOWN, &OPEN];
}

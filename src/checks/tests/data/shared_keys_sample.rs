// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A key table for the check of shared keys: each line marked `flagged` writes again a binding an earlier class
//! already writes, and no other line does.

/// A widget's class, which owns its keys.
pub mod Picker {
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE];
}

/// A page that uses the widget's keys as it should, and writes one of its own.
pub mod GoodPage {
    pub use super::Picker::{CHOOSE, MOVE};
    pub static RENAME: Binding = Binding::one(keys::N, KeyName::N, What::RENAME);
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE, &RENAME];
}

/// A page that copies the widget's keys, laid out differently, and a key with the same keys but another word.
pub mod CopyingPage {
    pub static SELECT: Binding = // flagged
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static PICK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE); // flagged
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::PRESS);
    pub static IN_HELP: &[&Binding] = &[&SELECT, &PICK, &PRESS];
}

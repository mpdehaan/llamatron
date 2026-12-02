// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main screen's keys and the start screen's.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The main screen: a letter opens each page, the arrows and Enter do the same, and Q quits, here alone.
pub mod MainPage {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, PageName, What};
    pub static ARRANGE: Binding = Binding::one(keys::A, KeyName::A, PageName::ARRANGE);
    pub static DRAWS: Binding = Binding::one(keys::D, KeyName::D, PageName::DRAWS);
    pub static EXPORT_HERE: Binding = Binding::one(keys::X, KeyName::X, What::EXPORT);
    pub static FILE: Binding = Binding::one(keys::F, KeyName::F, PageName::FILE);
    pub static FOOTER_ABOUT: Binding =
        Binding::one(keys::F3, KeyName::F3, legends::MSG_ABOUT_FOOTER_WHAT);
    pub static FOOTER_HELP: Binding =
        Binding::one(keys::F1, KeyName::F1, legends::MSG_HELP_FOOTER_WHAT);
    pub static GENERATORS: Binding = Binding::one(keys::G, KeyName::G, PageName::GENERATORS);
    pub static GROOVES: Binding = Binding::one(keys::V, KeyName::V, PageName::GROOVES);
    pub static IMPORT_HERE: Binding = Binding::one(keys::L, KeyName::L, What::IMPORT_MIDI);
    pub static INSTRUMENTS: Binding = Binding::one(keys::I, KeyName::I, PageName::INSTRUMENTS);
    pub use crate::keys::bindings::Shared::OPEN;
    pub static OPEN_SET_HERE: Binding = Binding::one(keys::O, KeyName::O, What::OPEN_SET);
    pub static PATTERNS: Binding = Binding::one(keys::P, KeyName::P, PageName::PATTERNS);
    pub static QUIT: Binding = Binding::one(keys::Q, KeyName::Q, What::QUIT);
    pub static SCALES: Binding = Binding::one(keys::Z, KeyName::Z, PageName::SCALES);
    pub use crate::keys::bindings::GridPicker::MOVE as SELECT;
    pub static SONGS: Binding = Binding::one(keys::S, KeyName::S, PageName::SONGS);
    pub static WIZARD: Binding = Binding::one(keys::W, KeyName::W, PageName::WIZARD);
    pub static CLASS: KeyClass = KeyClass {
        name: "MainPage",
        keys: &[
            &FILE,
            &SONGS,
            &WIZARD,
            &PATTERNS,
            &GENERATORS,
            &SCALES,
            &GROOVES,
            &INSTRUMENTS,
            &DRAWS,
            &ARRANGE,
            &OPEN_SET_HERE,
            &EXPORT_HERE,
            &IMPORT_HERE,
            &QUIT,
            &SELECT,
            &OPEN,
            &FOOTER_HELP,
            &FOOTER_ABOUT,
        ],
        help_only: &[
            &FILE,
            &SONGS,
            &WIZARD,
            &PATTERNS,
            &GENERATORS,
            &SCALES,
            &GROOVES,
            &INSTRUMENTS,
            &DRAWS,
            &ARRANGE,
            &OPEN_SET_HERE,
            &EXPORT_HERE,
            &IMPORT_HERE,
            &QUIT,
        ],
    };
}

/// The start screen: Enter starts.
pub mod StartScreen {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static START: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::START);
    pub static CLASS: KeyClass = KeyClass {
        name: "StartScreen",
        keys: &[&START],
        help_only: &[],
    };
}

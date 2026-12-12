// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the main screen and the start screen.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub(crate) mod MainPage {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, LegendWord, PageName};
    pub(crate) static ARRANGE: Binding = Binding::one(keys::A, KeyName::A, PageName::ARRANGE);
    pub(crate) static DRAWS: Binding = Binding::one(keys::D, KeyName::D, PageName::DRAWS);
    pub(crate) static EXPORT_HERE: Binding = Binding::one(keys::X, KeyName::X, LegendWord::EXPORT);
    pub(crate) static FILE: Binding = Binding::one(keys::F, KeyName::F, PageName::FILE);
    pub(crate) static FOOTER_ABOUT: Binding =
        Binding::one(keys::F3, KeyName::F3, legends::MSG_ABOUT_FOOTER_WHAT);
    pub(crate) static FOOTER_HELP: Binding =
        Binding::one(keys::F1, KeyName::F1, legends::MSG_HELP_FOOTER_WHAT);
    pub(crate) static GENERATORS: Binding = Binding::one(keys::G, KeyName::G, PageName::GENERATORS);
    pub(crate) static GROOVES: Binding = Binding::one(keys::V, KeyName::V, PageName::GROOVES);
    pub(crate) static IMPORT_HERE: Binding =
        Binding::one(keys::L, KeyName::L, LegendWord::IMPORT_MIDI);
    pub(crate) static MIXERS: Binding = Binding::one(keys::M, KeyName::M, PageName::MIXERS);
    pub(crate) use crate::keys::bindings::Shared::OPEN;
    pub(crate) static OPEN_SET_HERE: Binding =
        Binding::one(keys::O, KeyName::O, LegendWord::OPEN_SET);
    pub(crate) static PATTERNS: Binding = Binding::one(keys::P, KeyName::P, PageName::PATTERNS);
    pub(crate) static QUIT: Binding = Binding::one(keys::Q, KeyName::Q, LegendWord::QUIT);
    pub(crate) static SCALES: Binding = Binding::one(keys::Z, KeyName::Z, PageName::SCALES);
    pub(crate) use crate::keys::bindings::GridPicker::MOVE as SELECT;
    pub(crate) static SONGS: Binding = Binding::one(keys::S, KeyName::S, PageName::SONGS);
    pub(crate) static WIZARD: Binding = Binding::one(keys::W, KeyName::W, PageName::WIZARD);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "MainPage",
        keys: &[
            &FILE,
            &SONGS,
            &WIZARD,
            &PATTERNS,
            &GENERATORS,
            &SCALES,
            &GROOVES,
            &MIXERS,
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
            &MIXERS,
            &DRAWS,
            &ARRANGE,
            &OPEN_SET_HERE,
            &EXPORT_HERE,
            &IMPORT_HERE,
            &QUIT,
        ],
    };
}

pub(crate) mod StartScreen {
    use crate::keys::bindings::{keys, Binding, KeyName, LegendWord};
    pub(crate) static START: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::START);
}

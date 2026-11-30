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
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, PageName, What};
    pub static ARRANGE: Binding = Binding::one(keys::A, KeyName::A, PageName::ARRANGE);
    pub use crate::tables::keybindings::Page::BACK;
    pub static DRAWS: Binding = Binding::one(keys::D, KeyName::D, PageName::DRAWS);
    pub use crate::tables::keybindings::Page::EXPORT;
    pub static EXPORT_HERE: Binding = Binding::one(keys::X, KeyName::X, What::EXPORT);
    pub static FILE: Binding = Binding::one(keys::F, KeyName::F, PageName::FILE);
    pub static FOOTER_ABOUT: Binding =
        Binding::one(keys::F3, KeyName::F3, legends::MSG_ABOUT_FOOTER_WHAT);
    pub static FOOTER_HELP: Binding =
        Binding::one(keys::F1, KeyName::F1, legends::MSG_HELP_FOOTER_WHAT);
    pub static GENERATORS: Binding = Binding::one(keys::G, KeyName::G, PageName::GENERATORS);
    pub static GROOVES: Binding = Binding::one(keys::V, KeyName::V, PageName::GROOVES);
    pub use crate::tables::keybindings::Page::HELP;
    pub static IMPORT_HERE: Binding = Binding::one(keys::L, KeyName::L, What::IMPORT_MIDI);
    pub static INSTRUMENTS: Binding = Binding::one(keys::I, KeyName::I, PageName::INSTRUMENTS);
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Shared::OPEN;
    pub static OPEN_SET_HERE: Binding = Binding::one(keys::O, KeyName::O, What::OPEN_SET);
    pub static PATTERNS: Binding = Binding::one(keys::P, KeyName::P, PageName::PATTERNS);
    pub static QUIT: Binding = Binding::one(keys::Q, KeyName::Q, What::QUIT);
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO, SAVE};
    pub static SCALES: Binding = Binding::one(keys::Z, KeyName::Z, PageName::SCALES);
    pub use crate::tables::keybindings::GridPicker::MOVE as SELECT;
    pub use crate::tables::keybindings::Page::SILENCE;
    pub static SONGS: Binding = Binding::one(keys::S, KeyName::S, PageName::SONGS);
    pub use crate::tables::keybindings::Page::UNDO;
    pub static WIZARD: Binding = Binding::one(keys::W, KeyName::W, PageName::WIZARD);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &OPEN, &FOOTER_HELP, &FOOTER_ABOUT];
    pub static CLASS: KeyClass = KeyClass {
        name: "MainPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The start screen: Enter starts.
pub mod StartScreen {
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static START: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::START);
    pub static IN_HELP: &[&Binding] = &[&START];
    pub static IN_LEGEND: &[&Binding] = &[&START];
    pub static CLASS: KeyClass = KeyClass {
        name: "StartScreen",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

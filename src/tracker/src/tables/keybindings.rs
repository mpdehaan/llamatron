// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every key binding, a module for each page, dialog and component, each binding made from the names crate's keys
//! and the legend's names and words.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

use llamatron_names::keys;
use llamatron_strings::labels::PageName;
use llamatron_strings::legends::{self, KeyName, What};

/// The keys a binding answers to: one, several, or a key or keys each way for one that steps.
#[derive(Debug, PartialEq)]
pub enum Keys {
    One(&'static str),
    Many(&'static [&'static str]),
    Steps {
        back: &'static [&'static str],
        forward: &'static [&'static str],
    },
}

/// A binding: its keys, the name the legend shows for them, and what they are said to do.
#[derive(Debug, PartialEq)]
pub struct Binding {
    pub keys: Keys,
    pub name: &'static str,
    pub what: &'static str,
}

/// A class of bindings: its name, every binding in the order the F1 dialog lists them, and those the legend shows.
#[derive(Debug)]
pub struct KeyClass {
    pub name: &'static str,
    pub in_help: &'static [&'static Binding],
    pub in_legend: &'static [&'static Binding],
}

impl Binding {
    /// A binding of one key.
    pub const fn one(key: &'static str, name: &'static str, what: &'static str) -> Binding {
        Binding {
            keys: Keys::One(key),
            name,
            what,
        }
    }

    /// A binding of several keys that do one thing.
    pub const fn many(
        keys: &'static [&'static str],
        name: &'static str,
        what: &'static str,
    ) -> Binding {
        Binding {
            keys: Keys::Many(keys),
            name,
            what,
        }
    }
}

/// What every page has: the keys that work everywhere, which the F1 dialog lists first, and Esc, which goes back.
pub mod Page {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static ABOUT: Binding = Binding::one(keys::F3, KeyName::F3, What::ABOUT);
    pub static BACK: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::BACK);
    pub static EXPORT: Binding = Binding::one(keys::CTRL_X, KeyName::CTRL_X, What::EXPORT);
    pub static HELP: Binding = Binding::one(keys::F1, KeyName::F1, What::HELP);
    pub static OPEN_SET: Binding = Binding::one(keys::CTRL_O, KeyName::CTRL_O, What::OPEN_SET);
    pub static QUIT_NOW: Binding = Binding::one(keys::CTRL_C, KeyName::CTRL_C, What::QUIT_NOW);
    pub static REDO: Binding = Binding::one(keys::CTRL_Y, KeyName::CTRL_Y, What::REDO);
    pub static SAVE: Binding = Binding::one(keys::CTRL_S, KeyName::CTRL_S, What::SAVE);
    pub static SILENCE: Binding = Binding::one(keys::CTRL_T, KeyName::CTRL_T, What::SILENCE);
    pub static UNDO: Binding = Binding::one(keys::CTRL_Z, KeyName::CTRL_Z, What::UNDO);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "Page",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The main screen: a letter opens each page, the arrows and Enter do the same, and Q quits, here alone.
pub mod MainPage {
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, PageName, What};
    pub static ARRANGE: Binding = Binding::one(keys::A, KeyName::A, PageName::ARRANGE);
    pub use super::Page::BACK;
    pub static DRAWS: Binding = Binding::one(keys::D, KeyName::D, PageName::DRAWS);
    pub use super::Page::EXPORT;
    pub static EXPORT_HERE: Binding = Binding::one(keys::X, KeyName::X, What::EXPORT);
    pub static FILE: Binding = Binding::one(keys::F, KeyName::F, PageName::FILE);
    pub static FOOTER_ABOUT: Binding =
        Binding::one(keys::F3, KeyName::F3, legends::MSG_ABOUT_FOOTER_WHAT);
    pub static FOOTER_HELP: Binding =
        Binding::one(keys::F1, KeyName::F1, legends::MSG_HELP_FOOTER_WHAT);
    pub static GENERATORS: Binding = Binding::one(keys::G, KeyName::G, PageName::GENERATORS);
    pub static GROOVES: Binding = Binding::one(keys::V, KeyName::V, PageName::GROOVES);
    pub use super::Page::HELP;
    pub static IMPORT_HERE: Binding = Binding::one(keys::L, KeyName::L, What::IMPORT_MIDI);
    pub static INSTRUMENTS: Binding = Binding::one(keys::I, KeyName::I, PageName::INSTRUMENTS);
    pub static OPEN: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::OPEN);
    pub use super::Page::OPEN_SET;
    pub static OPEN_SET_HERE: Binding = Binding::one(keys::O, KeyName::O, What::OPEN_SET);
    pub static PATTERNS: Binding = Binding::one(keys::P, KeyName::P, PageName::PATTERNS);
    pub static QUIT: Binding = Binding::one(keys::Q, KeyName::Q, What::QUIT);
    pub use super::Page::{QUIT_NOW, REDO, SAVE};
    pub static SCALES: Binding = Binding::one(keys::Z, KeyName::Z, PageName::SCALES);
    pub static SELECT: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub use super::Page::SILENCE;
    pub static SONGS: Binding = Binding::one(keys::S, KeyName::S, PageName::SONGS);
    pub use super::Page::UNDO;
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
    pub static PAGES: &[&Binding] = &[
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
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "MainPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page of rows with a + row at the bottom: the keys every list of named things shares, and the keys of a search.
pub mod ListPage {
    pub use super::Page::ABOUT;
    use super::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD: Binding = Binding::one(keys::A, KeyName::A, What::ADD);
    pub static ADD_HERE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ADD);
    pub use super::Page::BACK;
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::UP],
            forward: &[keys::DOWN],
        },
        name: KeyName::UP_DOWN,
        what: What::CARRY,
    };
    pub static COPY: Binding = Binding::one(keys::C, KeyName::C, What::COPY);
    pub static DELETE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::DELETE);
    pub static DROP: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::M],
        KeyName::ENTER_ESC_M,
        What::DROP,
    );
    pub static EDIT: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::EDIT);
    pub use super::Page::{EXPORT, HELP};
    pub static MOVE: Binding = Binding::one(keys::M, KeyName::M, What::MOVE);
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static RENAME: Binding = Binding::many(&[keys::N, keys::F2], KeyName::N_F2, What::RENAME);
    pub use super::Page::SAVE;
    pub static SEARCH: Binding = Binding::one(keys::SLASH, KeyName::SLASH, What::SEARCH);
    pub static SEARCH_CANCEL: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::CANCEL);
    pub static SEARCH_COMPLETE: Binding = Binding::one(keys::TAB, KeyName::TAB, What::COMPLETE);
    pub static SEARCH_ERASE: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static SEARCH_KEEP: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::KEEP);
    pub static SEARCH_TYPE: Binding =
        Binding::many(keys::SEARCH_TYPES, KeyName::SEARCH_CHARACTERS, What::SEARCH);
    pub static SELECT: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub use super::Page::SILENCE;
    pub static SORT: Binding = Binding::one(keys::S, KeyName::S, What::SORT);
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page listing the named things of one section, with the list keys alone.
pub mod NamedListPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NamedListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Songs page: Space makes the selected song the current one, and Enter opens its settings.
pub mod SongsPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY};
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CURRENT: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_MAKE_CURRENT_WHAT);
    pub use super::ListPage::{
        DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use super::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE};
    pub static SETTINGS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::SETTINGS);
    pub use super::ListPage::SORT;
    pub use super::Page::{SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CURRENT,
        &SETTINGS,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CURRENT,
        &SETTINGS,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SongsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Patterns page, which lists the patterns in a tab for each group, always sorted, so it neither moves nor sorts: the
/// The tab bar widget: Left and Right, or [ and ], on the row of tabs go to the tab beside, and PgUp and PgDn go to the
/// tab before or after from anywhere under it; every row of tabs answers them alike.
pub mod TabBar {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ALONG_TABS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
            forward: &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        },
        name: KeyName::LEFT_RIGHT,
        what: What::MOVE,
    };
    pub static TAB_PAGES: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_TAB_WHAT,
    };
    pub static IN_HELP: &[&Binding] = &[&ALONG_TABS, &TAB_PAGES];
    pub static IN_LEGEND: &[&Binding] = &[&ALONG_TABS, &TAB_PAGES];
    pub static CLASS: KeyClass = KeyClass {
        name: "TabBar",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod PatternsPage {
    pub use super::ListPage::{ADD, ADD_HERE};
    pub use super::ListPage::{CARRY, COPY, DELETE, DROP, EDIT};
    pub use super::Page::ABOUT;
    pub use super::Page::{BACK, EXPORT};
    pub use super::TabBar::{ALONG_TABS, TAB_PAGES};
    use super::{keys, legends, Binding, KeyClass, KeyName};
    pub static GROUP: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GROUP_WHAT);
    pub use super::Page::HELP;
    pub static INTO_TAB: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_TAB_WHAT);
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub use super::ListPage::MOVE;
    pub static NEW_GROUP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_GROUP_WHAT);
    pub static NEW_PATTERN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_PATTERN_WHAT);
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub static TO_TABS: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TABS_WHAT);
    pub use super::Page::UNDO;
    pub static UNGROUP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_UNGROUP_WHAT,
    );
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ALONG_TABS,
        &NEW_PATTERN,
        &NEW_GROUP,
        &EDIT,
        &GROUP,
        &ADD,
        &RENAME,
        &COPY,
        &DELETE,
        &UNGROUP,
        &LISTEN,
        &STOP_LISTENING,
        &TO_TABS,
        &INTO_TAB,
        &TAB_PAGES,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ALONG_TABS,
        &NEW_PATTERN,
        &NEW_GROUP,
        &EDIT,
        &GROUP,
        &ADD,
        &RENAME,
        &COPY,
        &DELETE,
        &UNGROUP,
        &LISTEN,
        &STOP_LISTENING,
        &TO_TABS,
        &INTO_TAB,
        &TAB_PAGES,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scales page, with the list keys alone.
pub mod ScalesPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Generators page, which lists the generators by type, always sorted, so it neither moves nor sorts: Enter edits one,
pub mod GeneratorsPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The page that opens a set file: Enter opens the file or the directory under the cursor.
pub mod OpenPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static OPEN: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::OPEN);
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &OPEN,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &OPEN,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "OpenPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Instruments page, with the list keys alone.
pub mod InstrumentsPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "InstrumentsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grooves page: a factory groove can only be viewed and copied.
pub mod GroovesPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{keys, legends, Binding, KeyClass, KeyName};
    pub static VIEW: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_VIEW_WHAT);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &VIEW,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &VIEW,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GroovesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chain editor: its rows are the chain's steps, and N renames the chain itself.
pub mod ChainEditor {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY};
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHANGE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHANGE);
    pub use super::ListPage::{COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::REMOVE);
    pub static RENAME: Binding = Binding::many(
        &[keys::N, keys::F2],
        KeyName::N_F2,
        legends::MSG_RENAME_CHAIN_WHAT,
    );
    pub use super::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
        SORT,
    };
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CHANGE,
        &COPY,
        &REMOVE,
        &MOVE,
        &RENAME,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CHANGE,
        &COPY,
        &REMOVE,
        &MOVE,
        &RENAME,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChainEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chains a clip, a scene or a track runs: A adds one, M moves it, Bksp takes it out of the list.
pub mod GeneratorListPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static REMOVE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::REMOVE);
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &REMOVE,
        &MOVE,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &REMOVE,
        &MOVE,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A value field, the value widgets' keys: [ and ] step the value, ENTER types or chooses it, Space or ENTER turns a
/// toggle over, and Bksp gives it back; every value field answers them alike.
pub mod ValueField {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub static ENTER: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::EDIT);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE, &TOGGLE, &ENTER, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE, &TOGGLE, &ENTER, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ValueField",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page of settings: Up and Down pick a field, [ and ] change its value, Left and Right only ever move, and what Enter and
pub mod FieldPage {
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ACROSS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT],
            forward: &[keys::RIGHT],
        },
        name: KeyName::LEFT_RIGHT,
        what: What::MOVE,
    };
    pub static ALONG_BUTTONS: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static ALONG_CELLS: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Page::BACK;
    pub use super::Page::{EXPORT, HELP};
    pub static INTO_TAB: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_TAB_WHAT);
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub use super::TabBar::{ALONG_TABS, TAB_PAGES};
    pub use super::ValueField::{CLEAR, ENTER, LESS, MORE, TOGGLE};
    pub static RENAME: Binding = Binding::one(keys::F2, KeyName::F2, What::RENAME);
    pub use super::Page::SAVE;
    pub static SECTION: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_SECTION_WHAT,
    };
    pub static SELECT: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub use super::Page::SILENCE;
    pub static TO_TABS: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TABS_WHAT);
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "FieldPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The song wizard: a row of tabs over a box, a tab's parts listed at the left of the box and the settings of the part under
pub mod WizardPage {
    pub use super::FieldPage::ACROSS;
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD: Binding = Binding::one(keys::A, KeyName::A, What::ADD);
    pub use super::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub static BACK: Binding = Binding::one(keys::PAGEUP, KeyName::PAGE_UP, What::BACK);
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::UP],
            forward: &[keys::DOWN],
        },
        name: KeyName::UP_DOWN,
        what: What::CARRY,
    };
    pub use super::FieldPage::CLEAR;
    pub static CLOSE: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::CLOSE);
    pub static COPY: Binding = Binding::one(keys::C, KeyName::C, What::COPY);
    pub static DELETE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::DELETE);
    pub static DROP: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::M],
        KeyName::ENTER_ESC_M,
        What::DROP,
    );
    pub use super::FieldPage::ENTER;
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT: Binding = Binding::one(keys::I, KeyName::I, What::INSERT);
    pub static INTO_BOX: Binding = Binding::many(
        &[keys::TAB, keys::ENTER, keys::DOWN],
        KeyName::TAB,
        legends::MSG_INTO_TAB_WHAT,
    );
    pub static INTO_FIELDS: Binding =
        Binding::many(&[keys::ENTER, keys::RIGHT], KeyName::ENTER, What::EDIT);
    pub use super::FieldPage::{INTO_TAB, LESS};
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub use super::FieldPage::MORE;
    pub static MOVE: Binding = Binding::one(keys::M, KeyName::M, What::MOVE);
    pub static NEXT: Binding = Binding::one(keys::PAGEDOWN, KeyName::PAGE_DOWN, What::NEXT);
    pub use super::Page::OPEN_SET;
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REGENERATE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_REGENERATE_WHAT);
    pub use super::FieldPage::RENAME;
    pub static RENAME_RIFF: Binding = Binding::one(keys::N, KeyName::N, What::RENAME);
    pub use super::FieldPage::{SECTION, SELECT};
    pub use super::Page::{SAVE, SILENCE};
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub static TO_TREE: Binding = Binding::many(
        &[keys::ESCAPE, keys::LEFT],
        KeyName::ESCAPE,
        legends::MSG_WIZARD_TO_TREE_WHAT,
    );
    pub static TREE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub use super::Page::UNDO;
    pub static UP_FROM_BUTTONS: Binding =
        Binding::one(keys::UP, KeyName::UP, legends::MSG_WIZARD_TO_TREE_WHAT);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &CLOSE,
        &TO_TREE,
        &DROP,
        &TREE,
        &CARRY,
        &INTO_FIELDS,
        &INTO_BOX,
        &BACK,
        &NEXT,
        &PRESS,
        &UP_FROM_BUTTONS,
        &INSERT,
        &ADD,
        &COPY,
        &DELETE,
        &MOVE,
        &LISTEN,
        &STOP_LISTENING,
        &REGENERATE,
        &RENAME_RIFF,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CLOSE,
        &TO_TREE,
        &DROP,
        &TREE,
        &CARRY,
        &INTO_FIELDS,
        &INTO_BOX,
        &BACK,
        &NEXT,
        &PRESS,
        &UP_FROM_BUTTONS,
        &INSERT,
        &ADD,
        &COPY,
        &DELETE,
        &MOVE,
        &LISTEN,
        &STOP_LISTENING,
        &REGENERATE,
        &RENAME_RIFF,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "WizardPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The File page: its New and Save As buttons have no key.
pub mod FilePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "FilePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Song page, with the settings keys alone.
pub mod SongPage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SongPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scale page, with the settings keys alone.
pub mod ScalePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Draws page: each draw a section of settings over its strip, where Left and Right move between slots and [ and ] change one.
pub mod DrawsPage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static SLOT_LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static SLOT_MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub static TYPE_SLOT: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        What::TYPE,
    );
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TYPE_SLOT,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TYPE_SLOT,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The scene page, with the settings keys alone.
pub mod ScenePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScenePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The clip page: the settings keys, and J, which jumps to the clip's pattern in the pattern editor from any field, since the page has one pattern.
pub mod ClipPage {
    pub use super::FieldPage::ACROSS;
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD_PATTERN: Binding =
        Binding::one(keys::A, KeyName::A, legends::MSG_ADD_PATTERN_WHAT);
    pub use super::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub use super::Page::BACK;
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::UP],
            forward: &[keys::DOWN],
        },
        name: KeyName::UP_DOWN,
        what: What::CARRY,
    };
    pub use super::FieldPage::CLEAR;
    pub static DROP: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::M],
        KeyName::ENTER_ESC_M,
        What::DROP,
    );
    pub use super::FieldPage::{ENTER, INTO_TAB, LESS};
    pub use super::Page::{EXPORT, HELP};
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub use super::FieldPage::MORE;
    pub static MOVE_PATTERN: Binding =
        Binding::one(keys::M, KeyName::M, legends::MSG_MOVE_PATTERN_WHAT);
    pub static OPEN_PATTERN: Binding =
        Binding::one(keys::J, KeyName::J, legends::MSG_OPEN_PATTERN_WHAT);
    pub use super::FieldPage::{RENAME, SECTION, SELECT};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
        &CARRY,
        &ADD_PATTERN,
        &MOVE_PATTERN,
        &OPEN_PATTERN,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &CARRY,
        &ADD_PATTERN,
        &MOVE_PATTERN,
        &OPEN_PATTERN,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ClipPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The track editor: the settings keys.
pub mod TrackEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "TrackEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The instrument editor: the settings keys, K, which opens the Keyswitch Map from any field, as its button does, and L, which
pub mod InstrumentEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, legends, Binding, KeyClass, KeyName};
    pub static KEYSWITCH_MAP: Binding =
        Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_MAP_WHAT);
    pub use super::FieldPage::LESS;
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub use super::FieldPage::{MORE, RENAME, SECTION, SELECT};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
        &KEYSWITCH_MAP,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &KEYSWITCH_MAP,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "InstrumentEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A chain's statements about the draws, with the settings keys alone.
/// A built-in generator's statements about the draws, with the settings keys alone.
/// A generator's page drawn from its plugin's view: the settings keys, and on a row of cells, such as a drift's two versions
pub mod PluginEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static SLOT_LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static SLOT_MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &RENAME,
        &ALONG_BUTTONS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &ALONG_BUTTONS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PluginEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Description page: reading, it scrolls and E edits; editing, Tab moves between the text and the Save and Cancel buttons.
pub mod NotesPage {
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static CANCEL: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::CANCEL);
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub static EDIT: Binding = Binding::one(keys::E, KeyName::E, What::EDIT);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub use super::Page::{EXPORT, HELP};
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static NEW_LINE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_LINE_WHAT);
    pub use super::Page::OPEN_SET;
    pub static PRESS_BUTTON: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub use super::Page::{QUIT_NOW, REDO, SAVE};
    pub static SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::UP],
            forward: &[keys::DOWN],
        },
        name: KeyName::UP_DOWN,
        what: What::SCROLL,
    };
    pub static SELECT_BUTTON: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Page::SILENCE;
    pub static TO_BUTTONS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_BUTTONS_WHAT);
    pub static TO_TEXT: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TEXT_WHAT);
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &CANCEL,
        &SCROLL,
        &MOVE,
        &SELECT_BUTTON,
        &NEW_LINE,
        &PRESS_BUTTON,
        &EDIT,
        &CLEAR,
        &ERASE,
        &TO_BUTTONS,
        &TO_TEXT,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &CANCEL,
        &SCROLL,
        &MOVE,
        &SELECT_BUTTON,
        &NEW_LINE,
        &PRESS_BUTTON,
        &EDIT,
        &CLEAR,
        &ERASE,
        &TO_BUTTONS,
        &TO_TEXT,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NotesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page that edits steps under a cursor, with no keys of its own.
pub mod StepEditor {
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "StepEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// An editor of one row of numbers: Left and Right move along the row, and Up and Down change the number, since no row lies below the cursor.
pub mod OneRowEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static LESS: Binding = Binding::many(
        &[keys::DOWN, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::UP, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static MOVE: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static TYPE: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        What::TYPE,
    );
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &LESS, &MORE, &TYPE];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &LESS, &MORE, &TYPE];
    pub static CLASS: KeyClass = KeyClass {
        name: "OneRowEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The offsets editor, one row of an arp's offsets.
pub mod OffsetsEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static INSERT_STEP: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_STEP);
    pub use super::OneRowEditor::{LESS, MORE, MOVE};
    pub use super::Page::OPEN_SET;
    pub static PLAY: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_PLAY_WHAT,
    );
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_STEP);
    pub use super::Page::{SAVE, SILENCE};
    pub static SILENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_SILENT_WHAT,
    );
    pub use super::OneRowEditor::TYPE;
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &SILENT,
        &PLAY,
        &INSERT_STEP,
        &REMOVE_STEP,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &SILENT,
        &PLAY,
        &INSERT_STEP,
        &REMOVE_STEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "OffsetsEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chord editor, a progression's chords: the arrows move along the chords and between the Chord, #/b and Inv. rows.
pub mod ChordsEditor {
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_STEP: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_STEP);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static NEXT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::NEXT,
    );
    pub static NEXT_CHOICE: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::NEXT);
    pub use super::Page::OPEN_SET;
    pub static PICK: Binding =
        Binding::one(keys::H, KeyName::H, legends::MSG_PICK_PROGRESSION_WHAT);
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_STEP);
    pub use super::Page::{SAVE, SILENCE};
    pub static TYPE: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        What::TYPE,
    );
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &NEXT,
        &CHOOSE,
        &NEXT_CHOICE,
        &CLEAR,
        &INSERT_STEP,
        &REMOVE_STEP,
        &PICK,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &NEXT,
        &CHOOSE,
        &NEXT_CHOICE,
        &CLEAR,
        &INSERT_STEP,
        &REMOVE_STEP,
        &PICK,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordsEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of on-or-off steps: Left and Right move, Space or Enter turns a step on or off, I and D insert and remove.
pub mod StepRowEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static INSERT_STEP: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_STEP);
    pub static MOVE: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_STEP);
    pub use super::Page::{SAVE, SILENCE};
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER, keys::UP, keys::DOWN],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "StepRowEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A Guitarify's bar of strokes: Left and Right move, [ and ] change the stroke, Space or ENTER accents, I and D insert and remove, S the cell length, R a ready-made bar.
pub mod GuitarBarEditor {
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static ACCENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_ACCENT_WHAT,
    );
    pub use super::Page::BACK;
    pub static CELL_LENGTH: Binding =
        Binding::one(keys::S, KeyName::S, legends::MSG_CELL_LENGTH_WHAT);
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_CELL: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_CELL);
    pub static LESS: Binding = Binding::many(
        &[keys::DOWN, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::UP, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static MOVE: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Page::{OPEN_SET, QUIT_NOW};
    pub static READY_BARS: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_READY_BARS_WHAT);
    pub use super::Page::REDO;
    pub static REMOVE_CELL: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_CELL);
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &ACCENT,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &READY_BARS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &ACCENT,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &READY_BARS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GuitarBarEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The groove editor, one row of a groove's cells, with S for the cell length and N to rename.
pub mod GrooveEditor {
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CELL_LENGTH: Binding =
        Binding::one(keys::S, KeyName::S, legends::MSG_CELL_LENGTH_WHAT);
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_CELL: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_CELL);
    pub use super::OneRowEditor::{LESS, MORE, MOVE};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE_CELL: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_CELL);
    pub static RENAME: Binding = Binding::many(&[keys::N, keys::F2], KeyName::N_F2, What::RENAME);
    pub use super::OneRowEditor::TYPE;
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &RENAME,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GrooveEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Arrange: the keys change with what the cursor is on, a track's name, a scene's name, a clip or a +, so each meaning has a binding of its own.
pub mod ArrangePage {
    pub use super::Page::ABOUT;
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD_CHAIN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CHAIN_WHAT);
    pub static ADD_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_ADD_CLIP_WHAT);
    pub use super::Page::BACK;
    pub static BLANK_PATTERN: Binding =
        Binding::one(keys::B, KeyName::B, legends::MSG_BLANK_PATTERN_WHAT);
    pub static CLOSE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_CLOSE_DETAILS_WHAT);
    pub static COPY_CLIP: Binding = Binding::one(keys::C, KeyName::C, legends::MSG_COPY_CLIP_WHAT);
    pub static COPY_SCENE: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_SCENE_WHAT);
    pub static COPY_TRACK: Binding =
        Binding::one(keys::C, KeyName::C, legends::MSG_COPY_TRACK_WHAT);
    pub static DELETE_CLIP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_CLIP_WHAT,
    );
    pub static DELETE_SCENE: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_SCENE_WHAT,
    );
    pub static DELETE_TRACK: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_DELETE_TRACK_WHAT,
    );
    pub static EDIT_CLIP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EDIT_CLIP_WHAT);
    pub static ESCAPE_CELL: Binding = Binding::many(
        &[keys::ESCAPE],
        KeyName::ESCAPE,
        legends::MSG_OUT_OF_DETAILS_WHAT,
    );
    pub static ESCAPE_INSET: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CLOSE);
    pub use super::Page::EXPORT;
    pub static FRACTURE: Binding = Binding::one(keys::F, KeyName::F, legends::MSG_FRACTURE_WHAT);
    pub use super::Page::HELP;
    pub static HIDE_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_HIDE_DETAILS_WHAT);
    pub static INSERT_SCENE: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_SCENE_WHAT);
    pub static INSERT_TRACK: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_INSERT_TRACK_WHAT);
    pub static INSET_BARS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_JUMP_BAR_WHAT,
    };
    pub static INSET_MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static INSET_SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT_BRACKET],
            forward: &[keys::RIGHT_BRACKET],
        },
        name: KeyName::BRACKETS,
        what: legends::MSG_SCROLL_SIDEBAR_WHAT,
    };
    pub static INSET_ZOOM: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::MINUS],
            forward: &[keys::EQUALS],
        },
        name: KeyName::MINUS_EQUALS,
        what: legends::MSG_ZOOM_WHAT,
    };
    pub static INTO_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_DETAILS_WHAT);
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static CUT_CLIP: Binding = Binding::one(keys::T, KeyName::T, What::CUT_CLIP);
    pub static CUT_SCENE: Binding = Binding::one(keys::T, KeyName::T, What::CUT_SCENE);
    pub static CUT_TRACK: Binding = Binding::one(keys::T, KeyName::T, What::CUT_TRACK);
    pub static OPEN_DETAIL: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::OPEN);
    pub static OPEN_PATTERN: Binding =
        Binding::one(keys::J, KeyName::J, legends::MSG_OPEN_PATTERN_WHAT);
    pub use super::Page::OPEN_SET;
    pub static OUT_OF_DETAILS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_OUT_OF_DETAILS_WHAT);
    pub static MUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, What::MUTE);
    pub static UNMUTE_TRACK: Binding = Binding::one(keys::M, KeyName::M, What::UNMUTE);
    pub static SOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, What::SOLO);
    pub static UNSOLO_TRACK: Binding = Binding::one(keys::S, KeyName::S, What::UNSOLO);
    pub static PASTE: Binding = Binding::one(keys::P, KeyName::P, What::PASTE);
    pub static PICK_DETAIL: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static PLAY_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_CLIP_WHAT);
    pub static PLAY_SCENE: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SCENE_WHAT);
    pub static PLAY_SONG: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_PLAY_SONG_WHAT);
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_CHAIN: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_REMOVE_CHAIN_WHAT,
    );
    pub use super::Page::SAVE;
    pub static SCENE_SETTINGS: Binding = Binding::one(
        keys::ENTER,
        KeyName::ENTER,
        legends::MSG_SCENE_SETTINGS_WHAT,
    );
    pub static SCENE_VIEW: Binding =
        Binding::one(keys::V, KeyName::V, legends::MSG_SCENE_VIEW_WHAT);
    pub static SHOW_DETAILS: Binding =
        Binding::one(keys::D, KeyName::D, legends::MSG_SHOW_DETAILS_WHAT);
    pub use super::Page::SILENCE;
    pub static STEP_VISUALIZER: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT_BRACKET],
            forward: &[keys::RIGHT_BRACKET],
        },
        name: KeyName::BRACKETS,
        what: legends::MSG_STEP_VISUALIZER_WHAT,
    };
    pub static STOP_CLIP: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_CLIP_WHAT);
    pub static STOP_PLAYING: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_STOP_WHAT);
    pub static TO_CLIPS: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, legends::MSG_TO_CLIPS_WHAT);
    pub static TO_PLAYED: Binding = Binding::one(keys::V, KeyName::V, legends::MSG_TO_PLAYED_WHAT);
    pub static TO_WRITTEN: Binding =
        Binding::one(keys::V, KeyName::V, legends::MSG_TO_WRITTEN_WHAT);
    pub static TRACK_SETTINGS: Binding = Binding::one(
        keys::ENTER,
        KeyName::ENTER,
        legends::MSG_TRACK_SETTINGS_WHAT,
    );
    pub use super::Page::UNDO;
    pub static VISUALIZER: Binding =
        Binding::one(keys::Z, KeyName::Z, legends::MSG_VISUALIZER_WHAT);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &TO_CLIPS,
        &ESCAPE_CELL,
        &ESCAPE_INSET,
        &INSET_MOVE,
        &INSET_BARS,
        &TO_PLAYED,
        &TO_WRITTEN,
        &INSET_ZOOM,
        &INSET_SCROLL,
        &STEP_VISUALIZER,
        &OUT_OF_DETAILS,
        &MOVE,
        &PICK_DETAIL,
        &OPEN_DETAIL,
        &ADD_CHAIN,
        &REMOVE_CHAIN,
        &CLOSE_DETAILS,
        &PLAY_SONG,
        &PLAY_SCENE,
        &PLAY_CLIP,
        &STOP_PLAYING,
        &STOP_CLIP,
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
        &BLANK_PATTERN,
        &EDIT_CLIP,
        &OPEN_PATTERN,
        &CUT_CLIP,
        &COPY_CLIP,
        &DELETE_CLIP,
        &PASTE,
        &MUTE_TRACK,
        &UNMUTE_TRACK,
        &SOLO_TRACK,
        &UNSOLO_TRACK,
        &INSERT_SCENE,
        &CUT_SCENE,
        &SHOW_DETAILS,
        &HIDE_DETAILS,
        &INTO_DETAILS,
        &VISUALIZER,
        &FRACTURE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &TO_CLIPS,
        &ESCAPE_CELL,
        &ESCAPE_INSET,
        &INSET_MOVE,
        &INSET_BARS,
        &TO_PLAYED,
        &TO_WRITTEN,
        &INSET_ZOOM,
        &INSET_SCROLL,
        &STEP_VISUALIZER,
        &OUT_OF_DETAILS,
        &MOVE,
        &PICK_DETAIL,
        &OPEN_DETAIL,
        &ADD_CHAIN,
        &REMOVE_CHAIN,
        &CLOSE_DETAILS,
        &PLAY_SONG,
        &PLAY_SCENE,
        &PLAY_CLIP,
        &STOP_PLAYING,
        &STOP_CLIP,
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
        &BLANK_PATTERN,
        &EDIT_CLIP,
        &OPEN_PATTERN,
        &CUT_CLIP,
        &COPY_CLIP,
        &DELETE_CLIP,
        &PASTE,
        &MUTE_TRACK,
        &UNMUTE_TRACK,
        &SOLO_TRACK,
        &UNSOLO_TRACK,
        &INSERT_SCENE,
        &CUT_SCENE,
        &SHOW_DETAILS,
        &HIDE_DETAILS,
        &INTO_DETAILS,
        &VISUALIZER,
        &FRACTURE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ArrangePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The pattern editor's own keys, whichever view shows: Tab switches the view, S sizes the pattern and R opens Reconfigure.
pub mod PatternEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub static MUNGE: Binding = Binding::one(keys::M, KeyName::M, What::MUNGE);
    pub use super::Page::{OPEN_SET, QUIT_NOW};
    pub static RECONFIGURE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_RECONFIGURE_WHAT);
    pub use super::Page::REDO;
    pub static RENAME: Binding = Binding::one(keys::F2, KeyName::F2, What::RENAME);
    pub static RESIZE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SIZE_WHAT);
    pub use super::Page::{SAVE, SILENCE};
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub static TO_EDITOR: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_EDITOR_WHAT);
    pub static TO_ROLL: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_ROLL_WHAT);
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The rows view of the pattern editor: the cursor's keys, and the keys that insert and remove a step, which its legend shows.
pub mod PatternRows {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ENDS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::HOME],
            forward: &[keys::END],
        },
        name: KeyName::HOME_END,
        what: What::ENDS,
    };
    pub static INSERT_STEP: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_STEP);
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static REMOVE_STEP: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_STEP);
    pub static SECTION: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_SECTION_WHAT,
    };
    pub static IN_HELP: &[&Binding] = &[&MOVE, &ENDS, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRows",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The piano roll: one pencil, where every key does one thing, and Space or Enter on a note takes the note out as Bksp does. Its legend keeps to drawing, so X and G are listed by F1 alone. It neither inserts nor removes a step, as Live's piano roll never did.
pub mod PianoRoll {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ACCIDENTAL: Binding =
        Binding::one(keys::PERIOD, KeyName::PERIOD, legends::MSG_ACCIDENTAL_WHAT);
    pub static CHORD: Binding = Binding::one(keys::H, KeyName::H, legends::MSG_CHORD_WHAT);
    pub static ENDS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::HOME],
            forward: &[keys::END],
        },
        name: KeyName::HOME_END,
        what: What::ENDS,
    };
    pub static ENTRY_SIZE: Binding =
        Binding::one(keys::E, KeyName::E, legends::MSG_ENTRY_SIZE_WHAT);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static GRAB: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GRAB_WHAT);
    pub static KEYSWITCH: Binding = Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_WHAT);
    pub static KNIFE: Binding = Binding::one(keys::X, KeyName::X, legends::MSG_SPLIT_WHAT);
    pub static LONGER: Binding = Binding::one(
        keys::RIGHT_BRACKET,
        KeyName::RIGHT_BRACKET,
        legends::MSG_STRETCH_WHAT,
    );
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static PLACE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static SHORTER: Binding = Binding::one(
        keys::LEFT_BRACKET,
        KeyName::LEFT_BRACKET,
        legends::MSG_SHRINK_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &MOVE,
        &ENDS,
        &PLACE,
        &CHORD,
        &KEYSWITCH,
        &SHORTER,
        &LONGER,
        &KNIFE,
        &ACCIDENTAL,
        &ERASE,
        &GRAB,
        &ENTRY_SIZE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &MOVE,
        &PLACE,
        &CHORD,
        &KEYSWITCH,
        &SHORTER,
        &LONGER,
        &ACCIDENTAL,
        &ERASE,
        &ENTRY_SIZE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PianoRoll",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What the rows share: [ and ] step the value under the cursor, with -, + and = working too, as two legend entries, less and more.
pub mod PatternRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Degree row: digits type a degree, or on a drum pattern, where the row is called Note, letters type a note.
pub mod DegreeRow {
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub static DEGREE: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        legends::MSG_DEGREE_WHAT,
    );
    pub use super::PatternRow::{LESS, MORE};
    pub static NOTE: Binding = Binding::many(
        &[
            keys::A,
            keys::B,
            keys::C,
            keys::D,
            keys::E,
            keys::F,
            keys::G,
        ],
        KeyName::NOTE_LETTERS,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static TOGGLE_NOTE: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::TOGGLE);
    pub static IN_HELP: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DegreeRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Octave row: digits type an octave, and Bksp goes back to the default.
pub mod OctaveRow {
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static DEFAULT: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::DEFAULT);
    pub use super::PatternRow::{LESS, MORE};
    pub static TYPE: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        legends::MSG_TYPE_OCTAVE_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "OctaveRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Gate row: Enter types a length, and Bksp goes back to one step.
pub mod GateRow {
    pub use super::PatternRow::{LESS, MORE};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static ONE_STEP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_ONE_STEP_WHAT,
    );
    pub static TYPE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::TYPE);
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "GateRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers, like Velocity: digits type into the cell, and Enter asks for the number.
pub mod NumberRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static ASK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::TYPE);
    pub static DEFAULT: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::DEFAULT);
    pub use super::PatternRow::{LESS, MORE};
    pub static TYPE: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        What::TYPE,
    );
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "NumberRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers that a rest can hold too.
pub mod ControlRow {
    pub use super::NumberRow::{ASK, DEFAULT, TYPE};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "ControlRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A CC row.
pub mod CcRow {
    pub use super::NumberRow::{ASK, DEFAULT, TYPE};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row with a cycle of choices, like Dot: Space or Enter goes to the next, and [ and ] step back and forward as on every row, the one adjust system.
pub mod CycleRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::NEXT,
    );
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "CycleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The #/b row.
pub mod AccidentalRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccidentalRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Dot row.
pub mod DotRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Inversion row.
pub mod InversionRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "InversionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord row: Enter opens the chord picker, so Space alone goes to the next chord, and [ and ] step through them.
pub mod ChordRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::NEXT);
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tension row: Enter opens the Chord dialog, Space goes to the next single tension, and [ and ] step through them.
pub mod TensionRow {
    pub use super::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scale row: Enter opens the Chord dialog, Space goes to the next scale type, and [ and ] step through them.
pub mod ChordScaleRow {
    pub use super::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row that's on or off on each step: Space or Enter toggles.
pub mod ToggleRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub use super::PatternRow::{LESS, MORE};
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ToggleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Accent row.
pub mod AccentRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccentRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of the Keyswitch section, one slot of the instrument's Keyswitch Map.
pub mod KeyswitchSlotRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchSlotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Glide row.
pub mod GlideRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grab row.
pub mod GrabRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GrabRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Slide row.
pub mod SlideRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "SlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tie row.
pub mod TieRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TieRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A draw's Reset row, in the Use Draws section.
pub mod DrawResetRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawResetRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A register's +Note or +Vel row: Space or Enter cycles add, subtract and off, and [ and ] step back and forward.
pub mod RegisterRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "RegisterRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of a step's statement about the registers: Enter opens the picker of the part, Space goes to the next choice or number, and [ and ] step.
pub mod StatementRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::NEXT);
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "StatementRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A section's heading: Space or Enter opens a closed section and closes an open one.
pub mod SectionRow {
    use super::{keys, legends, Binding, KeyClass, KeyName};
    pub static CLOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_CLOSE_SECTION_WHAT,
    );
    pub use super::PatternRow::{LESS, MORE};
    pub static OPEN: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_OPEN_SECTION_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[&OPEN, &CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&OPEN, &CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "SectionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What every dialog has: Esc cancels.
pub mod Dialog {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CANCEL: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CANCEL);
    pub static IN_HELP: &[&Binding] = &[&CANCEL];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL];
    pub static CLASS: KeyClass = KeyClass {
        name: "Dialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The start screen: Enter starts.
pub mod StartScreen {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static START: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::START);
    pub static IN_HELP: &[&Binding] = &[&START];
    pub static IN_LEGEND: &[&Binding] = &[&START];
    pub static CLASS: KeyClass = KeyClass {
        name: "StartScreen",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A message: Enter or Esc closes it.
pub mod MessageDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding =
        Binding::many(&[keys::ENTER, keys::ESCAPE], KeyName::ENTER, What::CLOSE);
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "MessageDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A Yes or No question: Left and Right move between the buttons, Enter presses the selected one, and Esc answers No. A
/// The button row widget: Left and Right move between the buttons and ENTER presses the selected one; every row of
/// buttons answers them alike.
pub mod ButtonRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static ANSWER: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ANSWER);
    pub static SELECT: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static IN_HELP: &[&Binding] = &[&SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "ButtonRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod ConfirmDialog {
    pub use super::ButtonRow::{ANSWER, SELECT};
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static NO: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::NO);
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "ConfirmDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Quitting with unsaved changes: Left and Right choose a button, Enter presses it, Q quits without saving, S saves and then quits, and Esc cancels.
pub mod QuitDialog {
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ANSWER);
    pub static QUIT: Binding =
        Binding::one(keys::Q, KeyName::Q, legends::MSG_QUIT_WITHOUT_SAVING_WHAT);
    pub static SAVE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SAVE_THEN_QUIT_WHAT);
    pub static SELECT: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &SELECT, &PRESS, &QUIT, &SAVE];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &PRESS];
    pub static CLASS: KeyClass = KeyClass {
        name: "QuitDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The question asked before a set opens with its values corrected: the Yes or No dialog's keys.
pub mod CorrectionsDialog {
    pub use super::ConfirmDialog::{ANSWER, NO, SELECT};
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "CorrectionsDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What an import made and what it had to change: Enter or Esc closes it, as its one OK button.
pub mod ImportedDialog {
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportedDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The MIDI import's dialog of fields: Up and Down pick a field, [ and ] step one, Space or Enter flips a toggle, Enter renames the song, and on the buttons Left and Right choose and Enter presses.
pub mod ImportDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE_BUTTON: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub static RENAME: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::RENAME);
    pub static SELECT: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Pattern dialog: Up and Down pick a row, [ and ] step the scale length, where Enter is OK, Space or Enter flips the drum toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewPatternDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE_BUTTON: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static OK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_OK_WHAT);
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub static SELECT: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewPatternDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Riff dialog: Up and Down pick a row, [ and ] step a choice, where Enter writes the riff, Space or Enter flips the toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewRiffDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE_BUTTON: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub static SELECT: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static WRITE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_WRITE_RIFF_WHAT);
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewRiffDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A prompt for text: Left and Right move the cursor in it.
pub mod PromptDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static DONE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::DONE);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static MOVE: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PromptDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker, which searches as you type: Tab completes and Bksp erases once something is typed.
/// The picker widget: Up and Down move among the choices the search keeps, ENTER chooses, typing searches, Bksp erases
/// and Tab completes what is typed; every picker answers them alike.
pub mod Picker {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static COMPLETE: Binding = Binding::one(keys::TAB, KeyName::TAB, What::COMPLETE);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static SEARCH: Binding =
        Binding::many(keys::SEARCH_TYPES, KeyName::SEARCH_CHARACTERS, What::SEARCH);
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static CLASS: KeyClass = KeyClass {
        name: "Picker",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod ChoiceDialog {
    pub use super::Dialog::CANCEL;
    pub use super::Picker::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The PDF export page: the arrows move, Space or ENTER ticks a page or a track or presses a button, [ and ] step the
pub mod PdfExportPage {
    pub use super::Page::{ABOUT, BACK};
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::CHOOSE,
    );
    pub use super::Page::{EXPORT, HELP};
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static NEXT_PART: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_PART_WHAT);
    pub use super::Page::OPEN_SET;
    pub static PICK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub use super::Page::{QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static CLASS: KeyClass = KeyClass {
        name: "PdfExportPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Export dialog: the kinds of export by category, ENTER on MIDI opening a flyout of its kinds, where ENTER exports.
pub mod ExportDialog {
    pub use super::ChoiceDialog::CHOOSE;
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CLOSE_FLYOUT: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::BACK);
    pub use super::ChoiceDialog::{COMPLETE, ERASE};
    pub static EXPORT: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EXPORT_WHAT);
    pub use super::ChoiceDialog::{MOVE, SEARCH};
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ExportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker under headings: Space or Enter opens and closes a heading, PgUp and PgDn jump between headings, and typing searches every choice.
pub mod GroupedChoiceDialog {
    pub use super::ChoiceDialog::CHOOSE;
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::CLOSE,
    );
    pub use super::ChoiceDialog::{COMPLETE, ERASE};
    pub static HEADING: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_SECTION_WHAT,
    };
    pub use super::ChoiceDialog::MOVE;
    pub static OPEN: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::OPEN,
    );
    pub use super::ChoiceDialog::SEARCH;
    pub static START_SEARCH: Binding = Binding::many(
        keys::SEARCH_STARTS,
        KeyName::SEARCH_CHARACTERS,
        What::SEARCH,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &HEADING,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &HEADING,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GroupedChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Sound dialog: Up and Down move, Space or Enter opens a group's flyout, where Enter takes a sound and Esc or Left closes it; / searches every
pub mod SoundDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static CLOSE: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CLOSE);
    pub static COMPLETE: Binding = Binding::one(keys::TAB, KeyName::TAB, What::COMPLETE);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static FIND: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::OPEN);
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static MOVE_IN_FLYOUT: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static NOTE_LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static NOTE_MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static OPEN: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::OPEN,
    );
    pub static SEARCH: Binding = Binding::one(keys::SLASH, KeyName::SLASH, What::SEARCH);
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub static TAKE_NOTE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static TYPE: Binding =
        Binding::many(keys::SEARCH_TYPES, KeyName::SEARCH_CHARACTERS, What::SEARCH);
    pub static TYPE_NOTE: Binding = Binding::many(
        &[
            keys::A,
            keys::B,
            keys::C,
            keys::D,
            keys::E,
            keys::F,
            keys::G,
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
            keys::HASH,
        ],
        KeyName::NOTE_LETTERS,
        legends::MSG_TYPE_NOTE_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SoundDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A list where several choices can be picked: Up and Down move, Space turns one on or off, Enter finishes and Esc cancels.
/// The pick-many widget: Up and Down move, Space turns the choice under the cursor over, and ENTER finishes; every list of
/// several choices answers them alike.
pub mod PickMany {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static DONE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::DONE);
    pub static FLIP: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::TOGGLE);
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static IN_HELP: &[&Binding] = &[&MOVE, &FLIP, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &FLIP, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PickMany",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod PickManyDialog {
    pub use super::Dialog::CANCEL;
    pub use super::PickMany::{DONE, FLIP, MOVE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PickManyDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// An instrument's Keyswitch Map: Up and Down move through the ten slots and down to the buttons, Left and Right move between the slot's name and its note, N names the slot, Enter opens its note picker, Bksp empties it, and Esc is CANCEL; OK is Enter on its button.
pub mod KeyswitchMapDialog {
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static ALONG_BUTTONS: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub use super::Dialog::CANCEL;
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub static CLOSE_PICKER: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CLOSE);
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static NOTE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PLACE_NOTE_WHAT);
    pub static PICK_NOTE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT],
        KeyName::LEFT_RIGHT,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static PICK_OCTAVE: Binding = Binding::many(
        &[keys::UP, keys::DOWN],
        KeyName::UP_DOWN,
        legends::MSG_KEYSWITCH_OCTAVE_WHAT,
    );
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ANSWER);
    pub static RENAME: Binding = Binding::many(&[keys::N, keys::F2], KeyName::N_F2, What::RENAME);
    pub static TAKE_NOTE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static TO_NAME: Binding = Binding::one(
        keys::LEFT,
        KeyName::TO_THE_LEFT,
        legends::MSG_KEYSWITCH_NAME_WHAT,
    );
    pub static TO_NOTE: Binding = Binding::one(
        keys::RIGHT,
        KeyName::TO_THE_RIGHT,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchMapDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Row dialog, one row of numbers: Left and Right move, [ and ] change the number, I inserts a cell and D removes one, Bksp puts back the usual row, Enter is OK and Esc is CANCEL.
pub mod RowDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static DONE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::DONE);
    pub static INSERT_CELL: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_CELL);
    pub static LESS: Binding = Binding::many(
        &[keys::DOWN, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::UP, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static MOVE: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static REMOVE_CELL: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_CELL);
    pub static USUAL: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_USUAL_ROW_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "RowDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The dialog that picks a step's keyswitches: Up and Down move, Space turns the slot under the cursor on or off, a digit turns its slot on or off, Enter is OK and Esc is CANCEL, the two shown as buttons.
pub mod KeyswitchDialog {
    pub use super::Dialog::CANCEL;
    pub use super::PickManyDialog::{DONE, FLIP, MOVE};
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static TOGGLE_SLOT: Binding = Binding::many(
        &[
            keys::DIGIT_0,
            keys::DIGIT_1,
            keys::DIGIT_2,
            keys::DIGIT_3,
            keys::DIGIT_4,
            keys::DIGIT_5,
            keys::DIGIT_6,
            keys::DIGIT_7,
            keys::DIGIT_8,
            keys::DIGIT_9,
        ],
        KeyName::DIGITS,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord dialog, three lists side by side: the arrows move, Tab goes to the next list, Space turns a tension on or off, Space or Enter on a category of scales opens its flyout, where Enter picks, and Enter elsewhere takes the chord.
pub mod ChordDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static CLOSE_FLYOUT: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CLOSE);
    pub static FLIP: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::TOGGLE);
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static NEXT_LIST: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_LIST_WHAT);
    pub static OPEN: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::OPEN,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker laid out as a grid, which all four arrows move over and which doesn't search: Tab and Shift+Tab turn its pages.
/// The grid picker widget: the arrows move about the grid and off a page's edge to the next, ENTER chooses, and Tab and
/// Shift+Tab turn the pages; every grid picker answers them alike.
pub mod GridPicker {
    pub use super::Picker::CHOOSE;
    use super::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static OTHER_PAGE: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::SHIFT_TAB],
            forward: &[keys::TAB],
        },
        name: KeyName::TAB_SHIFT_TAB,
        what: What::OTHER_PAGE,
    };
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE, &OTHER_PAGE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &CHOOSE, &OTHER_PAGE];
    pub static CLASS: KeyClass = KeyClass {
        name: "GridPicker",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod GridChoiceDialog {
    pub use super::ChoiceDialog::SEARCH;
    pub use super::ChoiceDialog::{COMPLETE, ERASE};
    pub use super::Dialog::CANCEL;
    pub use super::GridPicker::{CHOOSE, MOVE, OTHER_PAGE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static CLASS: KeyClass = KeyClass {
        name: "GridChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The F1 dialog: Tab, Left and Right turn between its two panels, and F1 closes it like Enter and Esc, off the legend.
pub mod HelpDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::F1],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "HelpDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The About dialog: Enter or Esc closes it.
pub mod AboutDialog {
    pub use super::Dialog::CANCEL;
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "AboutDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the pages for the set, its songs, scales, instruments, grooves and draws.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub mod SongsPage {
    pub use crate::keys::bindings::ListPage::{ADD, ADD_HERE, CARRY, COPY};
    pub use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, LegendWord};
    pub static CURRENT: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_MAKE_CURRENT_WHAT);
    pub use crate::keys::bindings::ListPage::{
        DELETE, DROP, MOVE, RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub static SETTINGS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::SETTINGS);
    pub use crate::keys::bindings::ListPage::SORT;
    pub static CLASS: KeyClass = KeyClass {
        name: "SongsPage",
        keys: &[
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
        ],
        help_only: &[&SEARCH],
    };
}

pub mod ScalesPage {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::{EDIT, SEARCH};
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalesPage",
        keys: crate::keys::bindings::ListPage::CLASS.keys,
        help_only: &[&SEARCH],
    };
}

pub mod OpenPage {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::OPEN;
    pub static CLASS: KeyClass = KeyClass {
        name: "OpenPage",
        keys: &[
            &BACK,
            &SEARCH_CANCEL,
            &SELECT,
            &SEARCH_TYPE,
            &SEARCH_ERASE,
            &SEARCH_COMPLETE,
            &SEARCH_KEEP,
            &OPEN,
            &SEARCH,
        ],
        help_only: &[&SEARCH],
    };
}

pub mod GroovesPage {
    pub use crate::keys::bindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static VIEW: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_VIEW_WHAT);
    pub static CLASS: KeyClass = KeyClass {
        name: "GroovesPage",
        keys: &[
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
        ],
        help_only: &[&SEARCH],
    };
}

pub mod FilePage {
    pub use crate::keys::bindings::FieldPage::RENAME;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::{OPEN_SET, SAVE};
    pub static CLASS: KeyClass = KeyClass {
        name: "FilePage",
        keys: crate::keys::bindings::FieldPage::CLASS.keys,
        help_only: &[&RENAME],
    };
}

pub mod MixersPage {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "MixersPage",
        keys: crate::keys::bindings::FieldPage::CLASS.keys,
        help_only: &[],
    };
}

pub mod SongPage {
    pub use crate::keys::bindings::FieldPage::RENAME;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::EXPORT;
    pub static CLASS: KeyClass = KeyClass {
        name: "SongPage",
        keys: crate::keys::bindings::FieldPage::CLASS.keys,
        help_only: &[&RENAME],
    };
}

pub mod ScalePage {
    pub use crate::keys::bindings::FieldPage::RENAME;
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalePage",
        keys: crate::keys::bindings::FieldPage::CLASS.keys,
        help_only: &[&RENAME],
    };
}

pub mod DrawsPage {
    pub use crate::keys::bindings::FieldPage::{
        ALONG_CELLS, CLEAR, ENTER, LESS, MORE, SECTION, SELECT, TOGGLE,
    };
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::TYPE_DIGITS as TYPE_SLOT;
    pub use crate::keys::bindings::ValueField::{LESS as SLOT_LESS, MORE as SLOT_MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawsPage",
        keys: &[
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
        ],
        help_only: &[],
    };
}

pub mod InstrumentEditor {
    pub use crate::keys::bindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB,
    };
    pub use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static PREVIEW_PATTERN: Binding =
        Binding::one(keys::P, KeyName::P, legends::MSG_PREVIEW_WHAT);
    pub static KEYSWITCH_MAP: Binding =
        Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_MAP_WHAT);
    pub static RESET: Binding = Binding::one(keys::R, KeyName::R, legends::MSG_RESET_WHAT);
    pub static TRACK_SIDE: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_TRACK_SIDE_WHAT);
    pub use crate::keys::bindings::FieldPage::{
        LESS, MORE, RENAME, SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use crate::keys::bindings::Shared::{LISTEN, STOP_LISTENING};
    pub static CLASS: KeyClass = KeyClass {
        name: "InstrumentEditor",
        keys: &[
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
            &PREVIEW_PATTERN,
            &KEYSWITCH_MAP,
            &RESET,
            &LISTEN,
            &STOP_LISTENING,
            &TRACK_SIDE,
        ],
        help_only: &[&RENAME, &PREVIEW_PATTERN],
    };
}

pub mod NotesPage {
    pub use crate::keys::bindings::ListPage::SEARCH_CANCEL as CANCEL;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::ValueField::CLEAR;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, Keys, LegendWord};
    pub static EDIT: Binding = Binding::one(keys::E, KeyName::E, LegendWord::EDIT);
    pub use crate::keys::bindings::GridPicker::MOVE;
    pub use crate::keys::bindings::Picker::ERASE;
    pub static NEW_LINE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_LINE_WHAT);
    pub use crate::keys::bindings::Picker::CHOOSE as PRESS_BUTTON;
    pub static SCROLL: Binding = Binding {
        keys: Keys::Steps { back: &[keys::UP], forward: &[keys::DOWN] },
        name: KeyName::UP_DOWN,
        what: LegendWord::SCROLL,
    };
    pub use crate::keys::bindings::ButtonRow::SELECT as SELECT_BUTTON;
    pub static TO_BUTTONS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_BUTTONS_WHAT);
    pub static TO_TEXT: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TEXT_WHAT);
    pub static CLASS: KeyClass = KeyClass {
        name: "NotesPage",
        keys: &[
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
        ],
        help_only: &[],
    };
}

pub mod GrooveEditor {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::RENAME;
    pub use crate::keys::bindings::OneRowEditor::{LESS, MORE, MOVE, TYPE};
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::{CELL_LENGTH, INSERT_CELL, REMOVE_CELL};
    pub use crate::keys::bindings::ValueField::CLEAR;
    pub static CLASS: KeyClass = KeyClass {
        name: "GrooveEditor",
        keys: &[
            &BACK,
            &MOVE,
            &LESS,
            &MORE,
            &TYPE,
            &INSERT_CELL,
            &REMOVE_CELL,
            &CELL_LENGTH,
            &CLEAR,
            &RENAME,
        ],
        help_only: &[],
    };
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of list pages, settings pages, the song wizard and the editor of one row.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub mod ListPage {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD: Binding = Binding::one(keys::A, KeyName::A, What::ADD);
    pub static ADD_HERE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ADD);
    pub use crate::keys::bindings::Page::BACK;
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
    pub use crate::keys::bindings::ValueField::ENTER as EDIT;
    pub static MOVE: Binding = Binding::one(keys::M, KeyName::M, What::MOVE);
    pub use crate::keys::bindings::ListCursor::{
        CANCEL as SEARCH_CANCEL, COMPLETE as SEARCH_COMPLETE, ERASE as SEARCH_ERASE,
        KEEP as SEARCH_KEEP, MOVE as SELECT, START as SEARCH, TYPE as SEARCH_TYPE,
    };
    pub use crate::keys::bindings::Shared::RENAME;
    pub static SORT: Binding = Binding::one(keys::S, KeyName::S, What::SORT);
    pub static CLASS: KeyClass = KeyClass {
        name: "ListPage",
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

pub mod NamedListPage {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::SEARCH;
    pub static CLASS: KeyClass = KeyClass {
        name: "NamedListPage",
        keys: crate::keys::bindings::ListPage::CLASS.keys,
        help_only: &[&SEARCH],
    };
}

pub mod FieldPage {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static ACROSS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT],
            forward: &[keys::RIGHT],
        },
        name: KeyName::LEFT_RIGHT,
        what: What::MOVE,
    };
    pub use crate::keys::bindings::ButtonRow::{SELECT as ALONG_BUTTONS, SELECT as ALONG_CELLS};
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Picker::MOVE as SELECT;
    pub use crate::keys::bindings::Shared::{
        ESCAPE_TO_LIST, ESCAPE_TO_TABS, INTO_TAB, RENAME, TO_TABS,
    };
    pub use crate::keys::bindings::TabBar::{ALONG_TABS, TAB_PAGES};
    pub use crate::keys::bindings::TreeView::SECTION;
    pub use crate::keys::bindings::ValueField::{CLEAR, ENTER, LESS, MORE, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "FieldPage",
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
        ],
        help_only: &[&RENAME],
    };
}

/// The song wizard's page: a settings page whose tabs hold trees of nodes beside the panel of the node under the
/// cursor. ESC goes from a panel to its tree and from the tree to the tabs, and a tree's list of sections takes the
/// keys every list has.
pub mod WizardPage {
    pub use crate::keys::bindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, BACK, CLEAR, ENTER, ESCAPE_TO_LIST,
        ESCAPE_TO_TABS, INTO_TAB, LESS, MORE, RENAME, SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::{ADD, CARRY, COPY, DELETE, DROP, MOVE};
    pub static CLASS: KeyClass = KeyClass {
        name: "WizardPage",
        keys: &[
            &BACK,
            &ESCAPE_TO_LIST,
            &ESCAPE_TO_TABS,
            &DROP,
            &SELECT,
            &CARRY,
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
            &ADD,
            &COPY,
            &DELETE,
            &MOVE,
            &RENAME,
        ],
        help_only: &[&RENAME],
    };
}

pub mod OneRowEditor {
    pub use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::{
        LESS_OR_DOWN as LESS, MORE_OR_UP as MORE, TYPE_DIGITS as TYPE,
    };
    pub static CLASS: KeyClass = KeyClass {
        name: "OneRowEditor",
        keys: &[&BACK, &MOVE, &LESS, &MORE, &TYPE],
        help_only: &[],
    };
}

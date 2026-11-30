// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the pages every list and settings page is built on: a list page, a list of named things, a settings page and the song wizard's.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// A page of rows with a + row at the bottom: the keys every list of named things shares, and the keys of a search.
pub mod ListPage {
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static ADD: Binding = Binding::one(keys::A, KeyName::A, What::ADD);
    pub static ADD_HERE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ADD);
    pub use crate::tables::keybindings::Page::BACK;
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
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::ValueField::ENTER as EDIT;
    pub static MOVE: Binding = Binding::one(keys::M, KeyName::M, What::MOVE);
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static RENAME: Binding = Binding::many(&[keys::N, keys::F2], KeyName::N_F2, What::RENAME);
    pub use crate::tables::keybindings::ListCursor::{
        CANCEL as SEARCH_CANCEL, KEEP as SEARCH_KEEP, START as SEARCH,
    };
    pub use crate::tables::keybindings::ListCursor::{
        COMPLETE as SEARCH_COMPLETE, ERASE as SEARCH_ERASE,
    };
    pub use crate::tables::keybindings::ListCursor::{MOVE as SELECT, TYPE as SEARCH_TYPE};
    pub use crate::tables::keybindings::Page::SAVE;
    pub use crate::tables::keybindings::Page::SILENCE;
    pub static SORT: Binding = Binding::one(keys::S, KeyName::S, What::SORT);
    pub use crate::tables::keybindings::Page::UNDO;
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
    pub use crate::tables::keybindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use crate::tables::keybindings::{Binding, KeyClass};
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

/// A page of settings: Up and Down pick a field, [ and ] change its value, Left and Right only ever move, and what Enter and
pub mod FieldPage {
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static ACROSS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT],
            forward: &[keys::RIGHT],
        },
        name: KeyName::LEFT_RIGHT,
        what: What::MOVE,
    };
    pub use crate::tables::keybindings::ButtonRow::SELECT as ALONG_BUTTONS;
    pub use crate::tables::keybindings::ButtonRow::SELECT as ALONG_CELLS;
    pub use crate::tables::keybindings::Page::BACK;
    pub use crate::tables::keybindings::Page::SAVE;
    pub use crate::tables::keybindings::Page::SILENCE;
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Picker::MOVE as SELECT;
    pub use crate::tables::keybindings::Shared::INTO_TAB;
    pub use crate::tables::keybindings::Shared::RENAME;
    pub use crate::tables::keybindings::Shared::TO_TABS;
    pub use crate::tables::keybindings::TabBar::{ALONG_TABS, TAB_PAGES};
    pub use crate::tables::keybindings::TreeView::SECTION;
    pub use crate::tables::keybindings::ValueField::{CLEAR, ENTER, LESS, MORE, TOGGLE};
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
    pub use crate::tables::keybindings::FieldPage::ACROSS;
    pub use crate::tables::keybindings::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub use crate::tables::keybindings::ListPage::ADD;
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static BACK: Binding = Binding::one(keys::PAGEUP, KeyName::PAGE_UP, What::BACK);
    pub use crate::tables::keybindings::FieldPage::CLEAR;
    pub use crate::tables::keybindings::ListPage::CARRY;
    pub static CLOSE: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::CLOSE);
    pub use crate::tables::keybindings::FieldPage::ENTER;
    pub use crate::tables::keybindings::ListPage::COPY;
    pub use crate::tables::keybindings::ListPage::DELETE;
    pub use crate::tables::keybindings::ListPage::DROP;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub static INSERT: Binding = Binding::one(keys::I, KeyName::I, What::INSERT);
    pub static INTO_BOX: Binding = Binding::many(
        &[keys::TAB, keys::ENTER, keys::DOWN],
        KeyName::TAB,
        legends::MSG_INTO_TAB_WHAT,
    );
    pub static INTO_FIELDS: Binding =
        Binding::many(&[keys::ENTER, keys::RIGHT], KeyName::ENTER, What::EDIT);
    pub use crate::tables::keybindings::FieldPage::MORE;
    pub use crate::tables::keybindings::FieldPage::{INTO_TAB, LESS};
    pub use crate::tables::keybindings::ListPage::MOVE;
    pub use crate::tables::keybindings::Shared::LISTEN;
    pub static NEXT: Binding = Binding::one(keys::PAGEDOWN, KeyName::PAGE_DOWN, What::NEXT);
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Shared::PRESS;
    pub static REGENERATE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_REGENERATE_WHAT);
    pub use crate::tables::keybindings::FieldPage::RENAME;
    pub static RENAME_RIFF: Binding = Binding::one(keys::N, KeyName::N, What::RENAME);
    pub use crate::tables::keybindings::FieldPage::{SECTION, SELECT};
    pub use crate::tables::keybindings::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
    pub static TO_TREE: Binding = Binding::many(
        &[keys::ESCAPE, keys::LEFT],
        KeyName::ESCAPE,
        legends::MSG_WIZARD_TO_TREE_WHAT,
    );
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Picker::MOVE as TREE;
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

/// An editor of one row of numbers: Left and Right move along the row, and Up and Down change the number, since no row lies below the cursor.
pub mod OneRowEditor {
    pub use crate::tables::keybindings::ButtonRow::SELECT as MOVE;
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::LESS_OR_DOWN as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_UP as MORE;
    pub use crate::tables::keybindings::Shared::TYPE_DIGITS as TYPE;
    use crate::tables::keybindings::{Binding, KeyClass};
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

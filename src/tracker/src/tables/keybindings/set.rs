// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the set's pages: songs, scales, instruments, grooves, draws, notes, the file and opening one, and the song, scale, instrument and groove editors.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The Songs page: Space makes the selected song the current one, and Enter opens its settings.
pub mod SongsPage {
    pub use crate::tables::keybindings::ListPage::{ADD, ADD_HERE, CARRY, COPY};
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CURRENT: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, legends::MSG_MAKE_CURRENT_WHAT);
    pub use crate::tables::keybindings::ListPage::{
        DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use crate::tables::keybindings::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE};
    pub static SETTINGS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::SETTINGS);
    pub use crate::tables::keybindings::ListPage::SORT;
    pub use crate::tables::keybindings::Page::{SILENCE, UNDO};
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

/// The Scales page, with the list keys alone.
pub mod ScalesPage {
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
        name: "ScalesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The page that opens a set file: Enter opens the file or the directory under the cursor.
pub mod OpenPage {
    pub use crate::tables::keybindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE,
    };
    pub use crate::tables::keybindings::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub use crate::tables::keybindings::Shared::OPEN;
    use crate::tables::keybindings::{Binding, KeyClass};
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
        name: "InstrumentsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grooves page: a factory groove can only be viewed and copied.
pub mod GroovesPage {
    pub use crate::tables::keybindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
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

/// The File page: its New and Save As buttons have no key.
pub mod FilePage {
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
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
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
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
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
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
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use crate::tables::keybindings::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE,
    };
    pub use crate::tables::keybindings::Shared::TYPE_DIGITS as TYPE_SLOT;
    pub use crate::tables::keybindings::ValueField::LESS as SLOT_LESS;
    pub use crate::tables::keybindings::ValueField::MORE as SLOT_MORE;
    use crate::tables::keybindings::{Binding, KeyClass};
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

/// The instrument editor: the settings keys, K, which opens the Keyswitch Map from any field, as its button does, and L, which
pub mod InstrumentEditor {
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB,
    };
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static KEYSWITCH_MAP: Binding =
        Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_MAP_WHAT);
    pub use crate::tables::keybindings::FieldPage::LESS;
    pub use crate::tables::keybindings::FieldPage::{MORE, RENAME, SECTION, SELECT};
    pub use crate::tables::keybindings::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::LISTEN;
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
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

/// The Description page: reading, it scrolls and E edits; editing, Tab moves between the text and the Save and Cancel buttons.
pub mod NotesPage {
    pub use crate::tables::keybindings::ListPage::SEARCH_CANCEL as CANCEL;
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static EDIT: Binding = Binding::one(keys::E, KeyName::E, What::EDIT);
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Picker::ERASE;
    pub static NEW_LINE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_LINE_WHAT);
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO, SAVE};
    pub use crate::tables::keybindings::Picker::CHOOSE as PRESS_BUTTON;
    pub static SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::UP],
            forward: &[keys::DOWN],
        },
        name: KeyName::UP_DOWN,
        what: What::SCROLL,
    };
    pub use crate::tables::keybindings::ButtonRow::SELECT as SELECT_BUTTON;
    pub use crate::tables::keybindings::Page::SILENCE;
    pub static TO_BUTTONS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_BUTTONS_WHAT);
    pub static TO_TEXT: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TEXT_WHAT);
    pub use crate::tables::keybindings::Page::UNDO;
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

/// The groove editor, one row of a groove's cells, with S for the cell length and N to rename.
pub mod GrooveEditor {
    pub use crate::tables::keybindings::ListPage::RENAME;
    pub use crate::tables::keybindings::OneRowEditor::TYPE;
    pub use crate::tables::keybindings::OneRowEditor::{LESS, MORE, MOVE};
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE, UNDO};
    pub use crate::tables::keybindings::Shared::CELL_LENGTH;
    pub use crate::tables::keybindings::Shared::INSERT_CELL;
    pub use crate::tables::keybindings::Shared::REMOVE_CELL;
    use crate::tables::keybindings::{Binding, KeyClass};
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

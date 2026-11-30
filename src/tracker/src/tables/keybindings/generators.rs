// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the generators' pages: the list of generators, a chain, a list a track, scene or clip holds, a generator's page, and its offsets, chords, step row and guitar bar editors.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The Generators page, which lists the generators by type, always sorted, so it neither moves nor sorts: Enter edits one,
pub mod GeneratorsPage {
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

/// The chain editor: its rows are the chain's steps, and N renames the chain itself.
pub mod ChainEditor {
    pub use crate::tables::keybindings::ListPage::{ADD, ADD_HERE, CARRY};
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHANGE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHANGE);
    pub use crate::tables::keybindings::ListPage::{COPY, DELETE, DROP, EDIT, MOVE};
    pub use crate::tables::keybindings::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Shared::REMOVE;
    pub static RENAME: Binding = Binding::many(
        &[keys::N, keys::F2],
        KeyName::N_F2,
        legends::MSG_RENAME_CHAIN_WHAT,
    );
    pub use crate::tables::keybindings::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
        SORT,
    };
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE, UNDO};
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
    pub use crate::tables::keybindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE,
    };
    pub use crate::tables::keybindings::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO,
    };
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE, UNDO};
    pub use crate::tables::keybindings::Shared::REMOVE;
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

/// A chain's statements about the draws, with the settings keys alone.
/// A built-in generator's statements about the draws, with the settings keys alone.
/// A generator's page drawn from its plugin's view: the settings keys, and on a row of cells, such as a drift's two versions
pub mod PluginEditor {
    pub use crate::tables::keybindings::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use crate::tables::keybindings::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE,
    };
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

/// The offsets editor, one row of an arp's offsets.
pub mod OffsetsEditor {
    pub use crate::tables::keybindings::OneRowEditor::{LESS, MORE, MOVE};
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    pub use crate::tables::keybindings::Shared::INSERT_STEP;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static PLAY: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_PLAY_WHAT,
    );
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::REMOVE_STEP;
    pub static SILENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_SILENT_WHAT,
    );
    pub use crate::tables::keybindings::OneRowEditor::TYPE;
    pub use crate::tables::keybindings::Page::UNDO;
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
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Picker::CHOOSE;
    pub use crate::tables::keybindings::Shared::INSERT_STEP;
    pub use crate::tables::keybindings::Shared::NEXT_CHOICE as NEXT;
    pub use crate::tables::keybindings::Shared::NEXT_ON_SPACE as NEXT_CHOICE;
    pub use crate::tables::keybindings::ValueField::CLEAR;
    pub use crate::tables::keybindings::ValueField::LESS;
    pub use crate::tables::keybindings::ValueField::MORE;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static PICK: Binding =
        Binding::one(keys::H, KeyName::H, legends::MSG_PICK_PROGRESSION_WHAT);
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::REMOVE_STEP;
    pub use crate::tables::keybindings::Shared::TYPE_DIGITS as TYPE;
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
    pub use crate::tables::keybindings::ButtonRow::SELECT as MOVE;
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::INSERT_STEP;
    pub use crate::tables::keybindings::Shared::REMOVE_STEP;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER, keys::UP, keys::DOWN],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub use crate::tables::keybindings::Page::UNDO;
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
    pub use crate::tables::keybindings::Page::ABOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ACCENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_ACCENT_WHAT,
    );
    pub use crate::tables::keybindings::ButtonRow::SELECT as MOVE;
    pub use crate::tables::keybindings::Page::BACK;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW};
    pub use crate::tables::keybindings::Shared::CELL_LENGTH;
    pub use crate::tables::keybindings::Shared::INSERT_CELL;
    pub use crate::tables::keybindings::Shared::LESS_OR_DOWN as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_UP as MORE;
    pub static READY_BARS: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_READY_BARS_WHAT);
    pub use crate::tables::keybindings::Page::REDO;
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE, UNDO};
    pub use crate::tables::keybindings::Shared::REMOVE_CELL;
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

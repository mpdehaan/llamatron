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
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::{
        ADD, ADD_HERE, COPY, DELETE, EDIT, RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE,
        SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use crate::keys::bindings::Page::BACK;
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorsPage",
        keys: &[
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
        ],
        help_only: &[&SEARCH],
    };
}

/// The chain editor: its rows are the chain's steps, and N renames the chain itself.
pub mod ChainEditor {
    pub use crate::keys::bindings::ListPage::{ADD, ADD_HERE, CARRY};
    pub use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHANGE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHANGE);
    pub use crate::keys::bindings::ListPage::{COPY, DROP, MOVE};
    pub use crate::keys::bindings::Shared::REMOVE;
    pub static RENAME: Binding = Binding::many(
        &[keys::N, keys::F2],
        KeyName::N_F2,
        legends::MSG_RENAME_CHAIN_WHAT,
    );
    pub use crate::keys::bindings::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub static CLASS: KeyClass = KeyClass {
        name: "ChainEditor",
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
            &CHANGE,
            &COPY,
            &REMOVE,
            &MOVE,
            &RENAME,
            &SEARCH,
        ],
        help_only: &[&SEARCH],
    };
}

/// The chains a clip, a scene or a track runs: A adds one, M moves it, Bksp takes it out of the list.
pub mod GeneratorListPage {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ListPage::{
        ADD, ADD_HERE, CARRY, DROP, MOVE, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::REMOVE;
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorListPage",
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
            &REMOVE,
            &MOVE,
            &SEARCH,
        ],
        help_only: &[&SEARCH],
    };
}

/// A chain's statements about the draws, with the settings keys alone.
/// A built-in generator's statements about the draws, with the settings keys alone.
/// A generator's page drawn from its kind's view: the settings keys, and on a row of cells, such as a drift's two versions
pub mod GeneratorEditor {
    pub use crate::keys::bindings::FieldPage::{
        ALONG_BUTTONS, ALONG_CELLS, CLEAR, ENTER, LESS, MORE, RENAME, SECTION, SELECT, TOGGLE,
    };
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::ValueField::{LESS as SLOT_LESS, MORE as SLOT_MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorEditor",
        keys: &[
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
        ],
        help_only: &[&RENAME],
    };
}

/// The offsets editor, one row of an arp's offsets.
pub mod OffsetsEditor {
    pub use crate::keys::bindings::OneRowEditor::{LESS, MORE, MOVE};
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::INSERT_STEP;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static PLAY: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_PLAY_WHAT,
    );
    pub use crate::keys::bindings::Shared::REMOVE_STEP;
    pub static SILENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_SILENT_WHAT,
    );
    pub use crate::keys::bindings::OneRowEditor::TYPE;
    pub static CLASS: KeyClass = KeyClass {
        name: "OffsetsEditor",
        keys: &[
            &BACK,
            &MOVE,
            &LESS,
            &MORE,
            &TYPE,
            &SILENT,
            &PLAY,
            &INSERT_STEP,
            &REMOVE_STEP,
        ],
        help_only: &[],
    };
}

/// The chord editor, a progression's chords: the arrows move along the chords and between the Chord, #/b and Inv. rows.
pub mod ChordsEditor {
    pub use crate::keys::bindings::GridPicker::MOVE;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Picker::CHOOSE;
    pub use crate::keys::bindings::Shared::{
        INSERT_STEP, NEXT_CHOICE as NEXT, NEXT_ON_SPACE as NEXT_CHOICE,
    };
    pub use crate::keys::bindings::ValueField::{CLEAR, LESS, MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static PICK: Binding =
        Binding::one(keys::H, KeyName::H, legends::MSG_PICK_PROGRESSION_WHAT);
    pub use crate::keys::bindings::Shared::{REMOVE_STEP, TYPE_DIGITS as TYPE};
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordsEditor",
        keys: &[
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
        ],
        help_only: &[],
    };
}

/// A row of on-or-off steps: Left and Right move, Space or Enter turns a step on or off, I and D insert and remove.
pub mod StepRowEditor {
    pub use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::{INSERT_STEP, REMOVE_STEP};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER, keys::UP, keys::DOWN],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "StepRowEditor",
        keys: &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP],
        help_only: &[],
    };
}

/// A Guitarify's bar of strokes: Left and Right move, [ and ] change the stroke, Space or ENTER accents, I and D insert and remove, S the cell length, R a ready-made bar.
pub mod GuitarBarEditor {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ACCENT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_ACCENT_WHAT,
    );
    pub use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::{
        CELL_LENGTH, INSERT_CELL, LESS_OR_DOWN as LESS, MORE_OR_UP as MORE,
    };
    pub static READY_BARS: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_READY_BARS_WHAT);
    pub use crate::keys::bindings::Shared::REMOVE_CELL;
    pub static CLASS: KeyClass = KeyClass {
        name: "GuitarBarEditor",
        keys: &[
            &BACK,
            &MOVE,
            &LESS,
            &MORE,
            &ACCENT,
            &INSERT_CELL,
            &REMOVE_CELL,
            &CELL_LENGTH,
            &READY_BARS,
        ],
        help_only: &[],
    };
}

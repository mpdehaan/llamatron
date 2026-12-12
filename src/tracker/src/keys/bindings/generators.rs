// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the pages for generators and chains.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub(crate) mod GeneratorsPage {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "GeneratorsPage",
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

pub(crate) mod ChainEditor {
    pub(crate) use crate::keys::bindings::ListPage::{ADD, ADD_HERE, CARRY};
    pub(crate) use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CHANGE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::CHANGE);
    pub(crate) use crate::keys::bindings::ListPage::{COPY, DROP, MOVE};
    pub(crate) use crate::keys::bindings::Shared::REMOVE;
    pub(crate) static RENAME: Binding =
        Binding::one(keys::N, KeyName::N, legends::MSG_RENAME_CHAIN_WHAT);
    pub(crate) use crate::keys::bindings::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod GeneratorListPage {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ListPage::{
        ADD, ADD_HERE, CARRY, DROP, MOVE, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::REMOVE;
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod GeneratorEditor {
    pub(crate) use crate::keys::bindings::FieldPage::{
        ALONG_BUTTONS, ALONG_CELLS, CLEAR, ENTER, LESS, MORE, RENAME, SECTION, SELECT, TOGGLE,
    };
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::ValueField::{LESS as SLOT_LESS, MORE as SLOT_MORE};
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod OffsetsEditor {
    pub(crate) use crate::keys::bindings::OneRowEditor::{LESS, MORE, MOVE};
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::INSERT_STEP;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static PLAY: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, legends::MSG_PLAY_WHAT);
    pub(crate) use crate::keys::bindings::Shared::REMOVE_STEP;
    pub(crate) static SILENT: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, legends::MSG_SILENT_WHAT);
    pub(crate) use crate::keys::bindings::OneRowEditor::TYPE;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "OffsetsEditor",
        keys: &[&BACK, &MOVE, &LESS, &MORE, &TYPE, &SILENT, &PLAY, &INSERT_STEP, &REMOVE_STEP],
        help_only: &[],
    };
}

pub(crate) mod ChordsEditor {
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Picker::CHOOSE;
    pub(crate) use crate::keys::bindings::Shared::{
        INSERT_STEP, NEXT_CHOICE as NEXT, NEXT_ON_SPACE as NEXT_CHOICE,
    };
    pub(crate) use crate::keys::bindings::ValueField::{CLEAR, LESS, MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static PICK: Binding =
        Binding::one(keys::H, KeyName::H, legends::MSG_PICK_PROGRESSION_WHAT);
    pub(crate) use crate::keys::bindings::Shared::{REMOVE_STEP, TYPE_DIGITS as TYPE};
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod StepRowEditor {
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::{INSERT_STEP, REMOVE_STEP};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER, keys::UP, keys::DOWN],
        KeyName::SPACE_ENTER,
        LegendWord::TOGGLE,
    );
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "StepRowEditor",
        keys: &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP],
        help_only: &[],
    };
}

pub(crate) mod GuitarBarEditor {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static ACCENT: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, legends::MSG_ACCENT_WHAT);
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::{
        CELL_LENGTH, INSERT_CELL, LESS_OR_DOWN as LESS, MORE_OR_UP as MORE,
    };
    pub(crate) static READY_BARS: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_READY_BARS_WHAT);
    pub(crate) use crate::keys::bindings::Shared::REMOVE_CELL;
    pub(crate) static CLASS: KeyClass = KeyClass {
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

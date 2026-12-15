// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the Patterns page and the pattern editor.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub(crate) mod PatternsPage {
    pub(crate) use crate::keys::bindings::ListPage::{
        ADD, CARRY, COPY, DELETE, DROP, EDIT, MOVE, SORT,
    };
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::TabBar::{ALONG_TABS, TAB_PAGES};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static GROUP: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GROUP_WHAT);
    pub(crate) use crate::keys::bindings::Shared::{INTO_TAB, LISTEN};
    pub(crate) static NEW_GROUP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_GROUP_WHAT);
    pub(crate) static NEW_PATTERN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_PATTERN_WHAT);
    pub(crate) use crate::keys::bindings::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT,
    };
    pub(crate) use crate::keys::bindings::Shared::{STOP_LISTENING, TO_TABS};
    pub(crate) static UNGROUP: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_UNGROUP_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "PatternsPage",
        keys: &[
            &BACK,
            &DROP,
            &SEARCH_CANCEL,
            &SELECT,
            &CARRY,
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
            &MOVE,
            &SORT,
            &UNGROUP,
            &LISTEN,
            &STOP_LISTENING,
            &TO_TABS,
            &INTO_TAB,
            &TAB_PAGES,
            &SEARCH,
        ],
        help_only: &[&SEARCH],
    };
}

pub(crate) mod PatternEditor {
    pub(crate) use crate::keys::bindings::Page::BACK;
    pub(crate) use crate::keys::bindings::Shared::LISTEN;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static LOAD_OVER: Binding =
        Binding::one(keys::O, KeyName::O, legends::MSG_LOAD_OVER_WHAT);
    pub(crate) static MUNGE: Binding = Binding::one(keys::M, KeyName::M, LegendWord::MUNGE);
    pub(crate) static RECONFIGURE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_RECONFIGURE_WHAT);
    pub(crate) use crate::keys::bindings::ListPage::RENAME;
    pub(crate) static RESIZE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SIZE_WHAT);
    pub(crate) use crate::keys::bindings::Shared::STOP_LISTENING;
    pub(crate) static TO_EDITOR: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_EDITOR_WHAT);
    pub(crate) static TO_ROLL: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_ROLL_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "PatternEditor",
        keys: &[
            &BACK,
            &TO_ROLL,
            &TO_EDITOR,
            &RESIZE,
            &MUNGE,
            &RECONFIGURE,
            &LOAD_OVER,
            &LISTEN,
            &STOP_LISTENING,
            &RENAME,
        ],
        help_only: &[&LOAD_OVER, &RENAME],
    };
}

pub(crate) mod PatternRows {
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::Shared::{ENDS, INSERT_STEP, REMOVE_STEP};
    pub(crate) use crate::keys::bindings::TreeView::SECTION;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "PatternRows",
        keys: &[&MOVE, &ENDS, &SECTION, &INSERT_STEP, &REMOVE_STEP],
        help_only: &[&ENDS],
    };
}

pub(crate) mod PianoRoll {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static ACCIDENTAL: Binding =
        Binding::one(keys::PERIOD, KeyName::PERIOD, legends::MSG_ACCIDENTAL_WHAT);
    pub(crate) static CHORD: Binding = Binding::one(keys::H, KeyName::H, legends::MSG_CHORD_WHAT);
    pub(crate) use crate::keys::bindings::Shared::ENDS;
    pub(crate) static ENTRY_SIZE: Binding =
        Binding::one(keys::E, KeyName::E, legends::MSG_ENTRY_SIZE_WHAT);
    pub(crate) use crate::keys::bindings::Picker::ERASE;
    pub(crate) static GRAB: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GRAB_WHAT);
    pub(crate) static KEYSWITCH: Binding =
        Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_WHAT);
    pub(crate) static KNIFE: Binding = Binding::one(keys::X, KeyName::X, legends::MSG_SPLIT_WHAT);
    pub(crate) static LONGER: Binding =
        Binding::one(keys::RIGHT_BRACKET, KeyName::RIGHT_BRACKET, legends::MSG_STRETCH_WHAT);
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    pub(crate) static PLACE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub(crate) static SHORTER: Binding =
        Binding::one(keys::LEFT_BRACKET, KeyName::LEFT_BRACKET, legends::MSG_SHRINK_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "PianoRoll",
        keys: &[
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
        ],
        help_only: &[&ENDS, &KNIFE, &GRAB],
    };
}

pub(crate) mod KitGrid {
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    pub(crate) use crate::keys::bindings::Picker::ERASE;
    pub(crate) use crate::keys::bindings::Shared::{ENDS, TYPE};
    pub(crate) use crate::keys::bindings::ValueField::{CLEAR, LESS, MORE, TOGGLE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static HEAR_VOICE: Binding =
        Binding::one(keys::H, KeyName::H, legends::MSG_HEAR_VOICE_WHAT);
    pub(crate) static HIT: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, legends::MSG_HIT_WHAT);
    pub(crate) static INSTRUMENT: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_OPEN_INSTRUMENT_WHAT);
    pub(crate) use crate::keys::bindings::PatternEditor::{LOAD_OVER, RESIZE};
    pub(crate) static TO_LANES: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_LANES_WHAT);
    pub(crate) static TO_VOICES: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_VOICES_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "KitGrid",
        keys: &[
            &MOVE,
            &ENDS,
            &TO_LANES,
            &TO_VOICES,
            &LESS,
            &MORE,
            &HIT,
            &TYPE,
            &TOGGLE,
            &ERASE,
            &CLEAR,
            &HEAR_VOICE,
            &INSTRUMENT,
            &RESIZE,
            &LOAD_OVER,
        ],
        help_only: &[&ENDS, &RESIZE, &LOAD_OVER],
    };
}

pub(crate) mod PatternRow {

    pub(crate) use crate::keys::bindings::ValueField::{LESS, MORE};
}

pub(crate) mod DegreeRow {
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static DEGREE: Binding = Binding::many(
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
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) static NOTE: Binding = Binding::many(
        &[keys::A, keys::B, keys::C, keys::D, keys::E, keys::F, keys::G],
        KeyName::NOTE_LETTERS,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub(crate) use crate::keys::bindings::PianoRoll::PLACE;
    pub(crate) use crate::keys::bindings::PickMany::FLIP as TOGGLE_NOTE;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "DegreeRow",
        keys: &[&NOTE, &PLACE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR],
        help_only: &[],
    };
}

pub(crate) mod OctaveRow {
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) use crate::keys::bindings::Shared::DEFAULT;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static TYPE: Binding = Binding::many(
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
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "OctaveRow", keys: &[&TYPE, &LESS, &MORE, &DEFAULT], help_only: &[] };
}

pub(crate) mod GateRow {
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static ONE_STEP: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, legends::MSG_ONE_STEP_WHAT);
    pub(crate) use crate::keys::bindings::Shared::TYPE;
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "GateRow", keys: &[&LESS, &MORE, &TYPE, &ONE_STEP], help_only: &[] };
}

pub(crate) mod NumberRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) use crate::keys::bindings::Shared::{DEFAULT, TYPE as ASK, TYPE_DIGITS as TYPE};
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "NumberRow",
        keys: &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT],
        help_only: &[],
    };
}

pub(crate) mod CcRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        keys: crate::keys::bindings::NumberRow::CLASS.keys,
        help_only: &[],
    };
}

pub(crate) mod CycleRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) use crate::keys::bindings::Shared::NEXT_CHOICE as NEXT;
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "CycleRow", keys: &[&NEXT, &LESS, &MORE, &CLEAR], help_only: &[] };
}

pub(crate) mod AccidentalRow {
    pub(crate) use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "AccidentalRow", keys: &[&NEXT, &LESS, &MORE, &CLEAR], help_only: &[] };
}

pub(crate) mod DotRow {
    pub(crate) use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "DotRow", keys: &[&NEXT, &LESS, &MORE, &CLEAR], help_only: &[] };
}

pub(crate) mod InversionRow {
    pub(crate) use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "InversionRow", keys: &[&NEXT, &LESS, &MORE, &CLEAR], help_only: &[] };
}

pub(crate) mod ChordRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) use crate::keys::bindings::Picker::CHOOSE;
    pub(crate) use crate::keys::bindings::Shared::NEXT_ON_SPACE as NEXT;
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ChordRow",
        keys: &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub(crate) mod TensionRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub(crate) mod ChordScaleRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub(crate) mod ToggleRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ValueField::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "ToggleRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod AccentRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "AccentRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod KeyswitchSlotRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "KeyswitchSlotRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod GlideRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "GlideRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod GrabRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "GrabRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod SlideRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "SlideRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod TieRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "TieRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod DrawResetRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "DrawResetRow", keys: &[&TOGGLE, &CLEAR], help_only: &[] };
}

pub(crate) mod RegisterRow {
    pub(crate) use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "RegisterRow", keys: &[&NEXT, &LESS, &MORE, &CLEAR], help_only: &[] };
}

pub(crate) mod StatementRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::Picker::CHOOSE;
    pub(crate) use crate::keys::bindings::Shared::NEXT_ON_SPACE as NEXT;
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "StatementRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub(crate) mod SectionRow {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::TreeView::{CLOSE, OPEN};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "SectionRow", keys: &[&OPEN, &CLOSE], help_only: &[] };
}

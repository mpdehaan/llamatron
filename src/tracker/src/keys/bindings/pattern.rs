// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the Patterns page and the pattern editor.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub mod PatternsPage {
    pub use crate::keys::bindings::ListPage::{ADD, COPY, DELETE, EDIT};
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::TabBar::{ALONG_TABS, TAB_PAGES};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static GROUP: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GROUP_WHAT);
    pub use crate::keys::bindings::Shared::{INTO_TAB, LISTEN};
    pub static NEW_GROUP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_GROUP_WHAT);
    pub static NEW_PATTERN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_PATTERN_WHAT);
    pub use crate::keys::bindings::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT,
    };
    pub use crate::keys::bindings::Shared::{STOP_LISTENING, TO_TABS};
    pub static UNGROUP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_UNGROUP_WHAT,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternsPage",
        keys: &[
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
        ],
        help_only: &[&SEARCH],
    };
}

pub mod StepEditor {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::BACK;
    pub static CLASS: KeyClass = KeyClass {
        name: "StepEditor",
        keys: &[&BACK],
        help_only: &[],
    };
}

pub mod PatternEditor {
    pub use crate::keys::bindings::Page::BACK;
    pub use crate::keys::bindings::Shared::LISTEN;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static MUNGE: Binding = Binding::one(keys::M, KeyName::M, What::MUNGE);
    pub static RECONFIGURE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_RECONFIGURE_WHAT);
    pub use crate::keys::bindings::Shared::RENAME;
    pub static RESIZE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SIZE_WHAT);
    pub use crate::keys::bindings::Shared::STOP_LISTENING;
    pub static TO_EDITOR: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_EDITOR_WHAT);
    pub static TO_ROLL: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_ROLL_WHAT);
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternEditor",
        keys: &[
            &BACK,
            &TO_ROLL,
            &TO_EDITOR,
            &RESIZE,
            &MUNGE,
            &RECONFIGURE,
            &LISTEN,
            &STOP_LISTENING,
            &RENAME,
        ],
        help_only: &[&RENAME],
    };
}

pub mod PatternRows {
    pub use crate::keys::bindings::GridPicker::MOVE;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Shared::{ENDS, INSERT_STEP, REMOVE_STEP};
    pub use crate::keys::bindings::TreeView::SECTION;
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRows",
        keys: &[&MOVE, &ENDS, &SECTION, &INSERT_STEP, &REMOVE_STEP],
        help_only: &[&ENDS],
    };
}

pub mod PianoRoll {
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ACCIDENTAL: Binding =
        Binding::one(keys::PERIOD, KeyName::PERIOD, legends::MSG_ACCIDENTAL_WHAT);
    pub static CHORD: Binding = Binding::one(keys::H, KeyName::H, legends::MSG_CHORD_WHAT);
    pub use crate::keys::bindings::Shared::ENDS;
    pub static ENTRY_SIZE: Binding =
        Binding::one(keys::E, KeyName::E, legends::MSG_ENTRY_SIZE_WHAT);
    pub use crate::keys::bindings::Picker::ERASE;
    pub static GRAB: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GRAB_WHAT);
    pub static KEYSWITCH: Binding = Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_WHAT);
    pub static KNIFE: Binding = Binding::one(keys::X, KeyName::X, legends::MSG_SPLIT_WHAT);
    pub static LONGER: Binding = Binding::one(
        keys::RIGHT_BRACKET,
        KeyName::RIGHT_BRACKET,
        legends::MSG_STRETCH_WHAT,
    );
    pub use crate::keys::bindings::GridPicker::MOVE;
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
    pub static CLASS: KeyClass = KeyClass {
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

pub mod KitGrid {
    pub use crate::keys::bindings::GridPicker::MOVE;
    pub use crate::keys::bindings::Picker::ERASE;
    pub use crate::keys::bindings::Shared::{ENDS, TYPE};
    pub use crate::keys::bindings::ValueField::{CLEAR, LESS, MORE, TOGGLE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static HARDER: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        legends::MSG_HARDER_WHAT,
    );
    pub static HEAR_VOICE: Binding =
        Binding::one(keys::O, KeyName::O, legends::MSG_HEAR_VOICE_WHAT);
    pub static HIT: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        legends::MSG_HIT_WHAT,
    );
    pub static INSTRUMENT: Binding =
        Binding::one(keys::I, KeyName::I, legends::MSG_OPEN_INSTRUMENT_WHAT);
    pub use crate::keys::bindings::PatternEditor::RESIZE;
    pub static SOFTER: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        legends::MSG_SOFTER_WHAT,
    );
    pub static TO_LANES: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_LANES_WHAT);
    pub static TO_VOICES: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_VOICES_WHAT);
    pub static CLASS: KeyClass = KeyClass {
        name: "KitGrid",
        keys: &[
            &MOVE,
            &ENDS,
            &TO_LANES,
            &TO_VOICES,
            &SOFTER,
            &HARDER,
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
        ],
        help_only: &[&ENDS, &RESIZE],
    };
}

pub mod PatternRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ValueField::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRow",
        keys: &[&LESS, &MORE],
        help_only: &[],
    };
}

pub mod DegreeRow {
    pub use crate::keys::bindings::ValueField::CLEAR;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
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
    pub use crate::keys::bindings::PickMany::FLIP as TOGGLE_NOTE;
    pub static CLASS: KeyClass = KeyClass {
        name: "DegreeRow",
        keys: &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR],
        help_only: &[],
    };
}

pub mod OctaveRow {
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub use crate::keys::bindings::Shared::DEFAULT;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub static CLASS: KeyClass = KeyClass {
        name: "OctaveRow",
        keys: &[&TYPE, &LESS, &MORE, &DEFAULT],
        help_only: &[],
    };
}

pub mod GateRow {
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ONE_STEP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_ONE_STEP_WHAT,
    );
    pub use crate::keys::bindings::Shared::TYPE;
    pub static CLASS: KeyClass = KeyClass {
        name: "GateRow",
        keys: &[&LESS, &MORE, &TYPE, &ONE_STEP],
        help_only: &[],
    };
}

pub mod NumberRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub use crate::keys::bindings::Shared::{DEFAULT, TYPE as ASK, TYPE_DIGITS as TYPE};
    pub static CLASS: KeyClass = KeyClass {
        name: "NumberRow",
        keys: &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT],
        help_only: &[],
    };
}

pub mod ControlRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "ControlRow",
        keys: crate::keys::bindings::NumberRow::CLASS.keys,
        help_only: &[],
    };
}

pub mod CcRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        keys: crate::keys::bindings::NumberRow::CLASS.keys,
        help_only: &[],
    };
}

pub mod CycleRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub use crate::keys::bindings::Shared::NEXT_CHOICE as NEXT;
    pub use crate::keys::bindings::ValueField::CLEAR;
    pub static CLASS: KeyClass = KeyClass {
        name: "CycleRow",
        keys: &[&NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod AccidentalRow {
    pub use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "AccidentalRow",
        keys: &[&NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod DotRow {
    pub use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "DotRow",
        keys: &[&NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod InversionRow {
    pub use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "InversionRow",
        keys: &[&NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod ChordRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub use crate::keys::bindings::Picker::CHOOSE;
    pub use crate::keys::bindings::Shared::NEXT_ON_SPACE as NEXT;
    pub use crate::keys::bindings::ValueField::CLEAR;
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordRow",
        keys: &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod TensionRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub mod ChordScaleRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub mod ToggleRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ValueField::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "ToggleRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod AccentRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "AccentRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod KeyswitchSlotRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchSlotRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod GlideRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "GlideRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod GrabRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "GrabRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod SlideRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "SlideRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod TieRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "TieRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod DrawResetRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawResetRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

pub mod RegisterRow {
    pub use crate::keys::bindings::CycleRow::{CLEAR, NEXT};
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PatternRow::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "RegisterRow",
        keys: &[&NEXT, &LESS, &MORE, &CLEAR],
        help_only: &[],
    };
}

pub mod StatementRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Picker::CHOOSE;
    pub use crate::keys::bindings::Shared::NEXT_ON_SPACE as NEXT;
    pub use crate::keys::bindings::ValueField::CLEAR;
    pub static CLASS: KeyClass = KeyClass {
        name: "StatementRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

pub mod SectionRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::TreeView::{CLOSE, OPEN};
    pub static CLASS: KeyClass = KeyClass {
        name: "SectionRow",
        keys: &[&OPEN, &CLOSE],
        help_only: &[],
    };
}

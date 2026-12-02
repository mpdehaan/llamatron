// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the Patterns page and the pattern editor: its piano roll, its rows view and each kind of row.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The Patterns page, which lists the patterns in a tab for each group, always sorted, so it neither moves nor sorts;
/// `G` sets a pattern's group and the tab bar's keys go between the groups.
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

/// A page that edits steps under a cursor, with no keys of its own.
pub mod StepEditor {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Page::BACK;
    pub static CLASS: KeyClass = KeyClass {
        name: "StepEditor",
        keys: &[&BACK],
        help_only: &[],
    };
}

/// The pattern editor's own keys, whichever view shows: Tab switches the view, S sizes the pattern and R opens Reconfigure.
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

/// The rows view of the pattern editor: the cursor's keys, and the keys that insert and remove a step, which its legend shows.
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

/// The piano roll: one pencil, where every key does one thing, and Space or Enter on a note takes the note out as Bksp does. Its legend keeps to drawing, so X and G are listed by F1 alone. It neither inserts nor removes a step, as Live's piano roll never did.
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

/// What the rows share: [ and ] step the value under the cursor, with -, + and = working too, as two legend entries, less and more.
pub mod PatternRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ValueField::{LESS, MORE};
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRow",
        keys: &[&LESS, &MORE],
        help_only: &[],
    };
}

/// The Degree row: digits type a degree, or on a drum pattern, where the row is called Note, letters type a note.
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

/// The Octave row: digits type an octave, and Bksp goes back to the default.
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

/// The Gate row: Enter types a length, and Bksp goes back to one step.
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

/// A row of numbers, like Velocity: digits type into the cell, and Enter asks for the number.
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

/// A row of numbers that a rest can hold too.
pub mod ControlRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "ControlRow",
        keys: crate::keys::bindings::NumberRow::CLASS.keys,
        help_only: &[],
    };
}

/// A CC row.
pub mod CcRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        keys: crate::keys::bindings::NumberRow::CLASS.keys,
        help_only: &[],
    };
}

/// A row with a cycle of choices, like Dot: Space or Enter goes to the next, and [ and ] step back and forward as on every row, the one adjust system.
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

/// The #/b row.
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

/// The Dot row.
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

/// The Inversion row.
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

/// The Chord row: Enter opens the chord picker, so Space alone goes to the next chord, and [ and ] step through them.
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

/// The Tension row: Enter opens the Chord dialog, Space goes to the next single tension, and [ and ] step through them.
pub mod TensionRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

/// The Scale row: Enter opens the Chord dialog, Space goes to the next scale type, and [ and ] step through them.
pub mod ChordScaleRow {
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        keys: crate::keys::bindings::ChordRow::CLASS.keys,
        help_only: &[],
    };
}

/// A row that's on or off on each step: Space or Enter toggles.
pub mod ToggleRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ValueField::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "ToggleRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// The Accent row.
pub mod AccentRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "AccentRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// A row of the Keyswitch section, one slot of the instrument's Keyswitch Map.
pub mod KeyswitchSlotRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchSlotRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// The Glide row.
pub mod GlideRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "GlideRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// The Grab row.
pub mod GrabRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "GrabRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// The Slide row.
pub mod SlideRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "SlideRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// The Tie row.
pub mod TieRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "TieRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// A draw's Reset row, in the Use Draws section.
pub mod DrawResetRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::ToggleRow::{CLEAR, TOGGLE};
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawResetRow",
        keys: &[&TOGGLE, &CLEAR],
        help_only: &[],
    };
}

/// A register's +Note or +Vel row: Space or Enter cycles add, subtract and off, and [ and ] step back and forward.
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

/// A row of a step's statement about the registers: Enter opens the picker of the part, Space goes to the next choice or number, and [ and ] step.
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

/// A section's heading: Space or Enter opens a closed section and closes an open one.
pub mod SectionRow {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::TreeView::{CLOSE, OPEN};
    pub static CLASS: KeyClass = KeyClass {
        name: "SectionRow",
        keys: &[&OPEN, &CLOSE],
        help_only: &[],
    };
}

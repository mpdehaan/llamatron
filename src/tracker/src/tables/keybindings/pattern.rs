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
    pub use crate::tables::keybindings::ListPage::{ADD, ADD_HERE};
    pub use crate::tables::keybindings::ListPage::{CARRY, COPY, DELETE, DROP, EDIT};
    pub use crate::tables::keybindings::Page::ABOUT;
    pub use crate::tables::keybindings::Page::{BACK, EXPORT};
    pub use crate::tables::keybindings::TabBar::{ALONG_TABS, TAB_PAGES};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static GROUP: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GROUP_WHAT);
    pub use crate::tables::keybindings::ListPage::MOVE;
    pub use crate::tables::keybindings::Page::HELP;
    pub use crate::tables::keybindings::Shared::INTO_TAB;
    pub use crate::tables::keybindings::Shared::LISTEN;
    pub static NEW_GROUP: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_GROUP_WHAT);
    pub static NEW_PATTERN: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_NEW_PATTERN_WHAT);
    pub use crate::tables::keybindings::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use crate::tables::keybindings::Page::UNDO;
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
    pub use crate::tables::keybindings::Shared::TO_TABS;
    pub static UNGROUP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_UNGROUP_WHAT,
    );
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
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
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page that edits steps under a cursor, with no keys of its own.
pub mod StepEditor {
    pub use crate::tables::keybindings::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "StepEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The pattern editor's own keys, whichever view shows: Tab switches the view, S sizes the pattern and R opens Reconfigure.
pub mod PatternEditor {
    pub use crate::tables::keybindings::Page::{ABOUT, BACK, EXPORT, HELP};
    pub use crate::tables::keybindings::Shared::LISTEN;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static MUNGE: Binding = Binding::one(keys::M, KeyName::M, What::MUNGE);
    pub use crate::tables::keybindings::Page::{OPEN_SET, QUIT_NOW};
    pub static RECONFIGURE: Binding =
        Binding::one(keys::R, KeyName::R, legends::MSG_RECONFIGURE_WHAT);
    pub use crate::tables::keybindings::Page::REDO;
    pub use crate::tables::keybindings::Shared::RENAME;
    pub static RESIZE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SIZE_WHAT);
    pub use crate::tables::keybindings::Page::{SAVE, SILENCE};
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
    pub static TO_EDITOR: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_EDITOR_WHAT);
    pub static TO_ROLL: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_ROLL_WHAT);
    pub use crate::tables::keybindings::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The rows view of the pattern editor: the cursor's keys, and the keys that insert and remove a step, which its legend shows.
pub mod PatternRows {
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub use crate::tables::keybindings::Shared::ENDS;
    pub use crate::tables::keybindings::Shared::INSERT_STEP;
    pub use crate::tables::keybindings::Shared::REMOVE_STEP;
    pub use crate::tables::keybindings::TreeView::SECTION;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&MOVE, &ENDS, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRows",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The piano roll: one pencil, where every key does one thing, and Space or Enter on a note takes the note out as Bksp does. Its legend keeps to drawing, so X and G are listed by F1 alone. It neither inserts nor removes a step, as Live's piano roll never did.
pub mod PianoRoll {
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ACCIDENTAL: Binding =
        Binding::one(keys::PERIOD, KeyName::PERIOD, legends::MSG_ACCIDENTAL_WHAT);
    pub static CHORD: Binding = Binding::one(keys::H, KeyName::H, legends::MSG_CHORD_WHAT);
    pub use crate::tables::keybindings::Shared::ENDS;
    pub static ENTRY_SIZE: Binding =
        Binding::one(keys::E, KeyName::E, legends::MSG_ENTRY_SIZE_WHAT);
    pub use crate::tables::keybindings::Picker::ERASE;
    pub static GRAB: Binding = Binding::one(keys::G, KeyName::G, legends::MSG_GRAB_WHAT);
    pub static KEYSWITCH: Binding = Binding::one(keys::K, KeyName::K, legends::MSG_KEYSWITCH_WHAT);
    pub static KNIFE: Binding = Binding::one(keys::X, KeyName::X, legends::MSG_SPLIT_WHAT);
    pub static LONGER: Binding = Binding::one(
        keys::RIGHT_BRACKET,
        KeyName::RIGHT_BRACKET,
        legends::MSG_STRETCH_WHAT,
    );
    pub use crate::tables::keybindings::GridPicker::MOVE;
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
    pub static IN_HELP: &[&Binding] = &[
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
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &MOVE,
        &PLACE,
        &CHORD,
        &KEYSWITCH,
        &SHORTER,
        &LONGER,
        &ACCIDENTAL,
        &ERASE,
        &ENTRY_SIZE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PianoRoll",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What the rows share: [ and ] step the value under the cursor, with -, + and = working too, as two legend entries, less and more.
pub mod PatternRow {
    pub use crate::tables::keybindings::ValueField::LESS;
    pub use crate::tables::keybindings::ValueField::MORE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Degree row: digits type a degree, or on a drum pattern, where the row is called Note, letters type a note.
pub mod DegreeRow {
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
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
    pub use crate::tables::keybindings::PickMany::FLIP as TOGGLE_NOTE;
    pub static IN_HELP: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DegreeRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Octave row: digits type an octave, and Bksp goes back to the default.
pub mod OctaveRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::Shared::DEFAULT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "OctaveRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Gate row: Enter types a length, and Bksp goes back to one step.
pub mod GateRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static ONE_STEP: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_ONE_STEP_WHAT,
    );
    pub use crate::tables::keybindings::Shared::TYPE;
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "GateRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers, like Velocity: digits type into the cell, and Enter asks for the number.
pub mod NumberRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::Shared::DEFAULT;
    pub use crate::tables::keybindings::Shared::TYPE as ASK;
    pub use crate::tables::keybindings::Shared::TYPE_DIGITS as TYPE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "NumberRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers that a rest can hold too.
pub mod ControlRow {
    pub use crate::tables::keybindings::NumberRow::{ASK, DEFAULT, TYPE};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "ControlRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A CC row.
pub mod CcRow {
    pub use crate::tables::keybindings::NumberRow::{ASK, DEFAULT, TYPE};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row with a cycle of choices, like Dot: Space or Enter goes to the next, and [ and ] step back and forward as on every row, the one adjust system.
pub mod CycleRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::Shared::NEXT_CHOICE as NEXT;
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "CycleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The #/b row.
pub mod AccidentalRow {
    pub use crate::tables::keybindings::CycleRow::{CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccidentalRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Dot row.
pub mod DotRow {
    pub use crate::tables::keybindings::CycleRow::{CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Inversion row.
pub mod InversionRow {
    pub use crate::tables::keybindings::CycleRow::{CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "InversionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord row: Enter opens the chord picker, so Space alone goes to the next chord, and [ and ] step through them.
pub mod ChordRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::Picker::CHOOSE;
    pub use crate::tables::keybindings::Shared::NEXT_ON_SPACE as NEXT;
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tension row: Enter opens the Chord dialog, Space goes to the next single tension, and [ and ] step through them.
pub mod TensionRow {
    pub use crate::tables::keybindings::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scale row: Enter opens the Chord dialog, Space goes to the next scale type, and [ and ] step through them.
pub mod ChordScaleRow {
    pub use crate::tables::keybindings::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row that's on or off on each step: Space or Enter toggles.
pub mod ToggleRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ValueField::CLEAR;
    pub use crate::tables::keybindings::ValueField::TOGGLE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ToggleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Accent row.
pub mod AccentRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccentRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of the Keyswitch section, one slot of the instrument's Keyswitch Map.
pub mod KeyswitchSlotRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchSlotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Glide row.
pub mod GlideRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grab row.
pub mod GrabRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GrabRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Slide row.
pub mod SlideRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "SlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tie row.
pub mod TieRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TieRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A draw's Reset row, in the Use Draws section.
pub mod DrawResetRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::ToggleRow::{CLEAR, TOGGLE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawResetRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A register's +Note or +Vel row: Space or Enter cycles add, subtract and off, and [ and ] step back and forward.
pub mod RegisterRow {
    pub use crate::tables::keybindings::CycleRow::{CLEAR, NEXT};
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "RegisterRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of a step's statement about the registers: Enter opens the picker of the part, Space goes to the next choice or number, and [ and ] step.
pub mod StatementRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::Picker::CHOOSE;
    pub use crate::tables::keybindings::Shared::NEXT_ON_SPACE as NEXT;
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "StatementRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A section's heading: Space or Enter opens a closed section and closes an open one.
pub mod SectionRow {
    pub use crate::tables::keybindings::PatternRow::{LESS, MORE};
    pub use crate::tables::keybindings::TreeView::{CLOSE, OPEN};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&OPEN, &CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&OPEN, &CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "SectionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

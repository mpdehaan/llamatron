// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every key binding, a module for each page, dialog and component, each binding made from the names crate's keys
//! and the legend's names and words.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

use llamatron_names::keys;
use llamatron_strings::labels::PageName;
use llamatron_strings::legends::{self, KeyName, What};

mod arrange;
mod dialogs;
mod frameworks;
mod generators;
mod main;
mod pattern;
mod set;

pub use arrange::{ArrangePage, ClipPage, ScenePage, TrackEditor};
pub use dialogs::{
    AboutDialog, ChoiceDialog, ChordDialog, ConfirmDialog, CorrectionsDialog, ExportDialog,
    GridChoiceDialog, GroupedChoiceDialog, HelpDialog, ImportDialog, ImportedDialog,
    KeyswitchDialog, KeyswitchMapDialog, MessageDialog, NewPatternDialog, NewRiffDialog,
    PdfExportPage, PickManyDialog, PromptDialog, QuitDialog, RowDialog, SoundDialog,
};
pub use frameworks::{FieldPage, ListPage, NamedListPage, OneRowEditor, WizardPage};
pub use generators::{
    ChainEditor, ChordsEditor, GeneratorEditor, GeneratorListPage, GeneratorsPage, GuitarBarEditor,
    OffsetsEditor, StepRowEditor,
};
pub use main::{MainPage, StartScreen};
pub use pattern::{
    AccentRow, AccidentalRow, CcRow, ChordRow, ChordScaleRow, ControlRow, CycleRow, DegreeRow,
    DotRow, DrawResetRow, GateRow, GlideRow, GrabRow, InversionRow, KeyswitchSlotRow, NumberRow,
    OctaveRow, PatternEditor, PatternRow, PatternRows, PatternsPage, PianoRoll, RegisterRow,
    SectionRow, SlideRow, StatementRow, StepEditor, TensionRow, TieRow, ToggleRow,
};
pub use set::{
    DrawsPage, FilePage, GrooveEditor, GroovesPage, InstrumentEditor, InstrumentsPage, NotesPage,
    OpenPage, ScalePage, ScalesPage, SongPage, SongsPage,
};

/// The keys a binding answers to: one, several, or a key or keys each way for one that steps.
#[derive(Debug, PartialEq)]
pub enum Keys {
    One(&'static str),
    Many(&'static [&'static str]),
    Steps {
        back: &'static [&'static str],
        forward: &'static [&'static str],
    },
}

/// A binding: its keys, the name the legend shows for them, and what they are said to do.
#[derive(Debug, PartialEq)]
pub struct Binding {
    pub keys: Keys,
    pub name: &'static str,
    pub what: &'static str,
}

/// A class of bindings: its name, every binding in the order the F1 dialog lists them, and those the legend shows.
#[derive(Debug)]
pub struct KeyClass {
    pub name: &'static str,
    pub in_help: &'static [&'static Binding],
    pub in_legend: &'static [&'static Binding],
}

impl Binding {
    /// A binding of one key.
    pub const fn one(key: &'static str, name: &'static str, what: &'static str) -> Binding {
        Binding {
            keys: Keys::One(key),
            name,
            what,
        }
    }

    /// A binding of several keys that do one thing.
    pub const fn many(
        keys: &'static [&'static str],
        name: &'static str,
        what: &'static str,
    ) -> Binding {
        Binding {
            keys: Keys::Many(keys),
            name,
            what,
        }
    }
}

/// What every page has: the keys that work everywhere, which the F1 dialog lists first, and Esc, which goes back.
pub mod Page {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static ABOUT: Binding = Binding::one(keys::F3, KeyName::F3, What::ABOUT);
    pub static BACK: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::BACK);
    pub static EXPORT: Binding = Binding::one(keys::CTRL_X, KeyName::CTRL_X, What::EXPORT);
    pub static HELP: Binding = Binding::one(keys::F1, KeyName::F1, What::HELP);
    pub static OPEN_SET: Binding = Binding::one(keys::CTRL_O, KeyName::CTRL_O, What::OPEN_SET);
    pub static QUIT_NOW: Binding = Binding::one(keys::CTRL_C, KeyName::CTRL_C, What::QUIT_NOW);
    pub static REDO: Binding = Binding::one(keys::CTRL_Y, KeyName::CTRL_Y, What::REDO);
    pub static SAVE: Binding = Binding::one(keys::CTRL_S, KeyName::CTRL_S, What::SAVE);
    pub static SILENCE: Binding = Binding::one(keys::CTRL_T, KeyName::CTRL_T, What::SILENCE);
    pub static UNDO: Binding = Binding::one(keys::CTRL_Z, KeyName::CTRL_Z, What::UNDO);
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "Page",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The list cursor widget: Up and Down over the rows a search keeps; `/` starts a search, typing keeps the rows holding
/// what is typed, Bksp erases, Tab completes, ENTER keeps the cursor and ESC puts it back.
pub mod ListCursor {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CANCEL: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, What::CANCEL);
    pub use super::Picker::{COMPLETE, ERASE, MOVE};
    pub static KEEP: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::KEEP);
    pub static START: Binding = Binding::one(keys::SLASH, KeyName::SLASH, What::SEARCH);
    pub use super::Picker::SEARCH as TYPE;
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &TYPE, &ERASE, &COMPLETE, &KEEP, &START];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &TYPE, &ERASE, &COMPLETE, &KEEP, &START];
    pub static CLASS: KeyClass = KeyClass {
        name: "ListCursor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The tab bar widget: Left and Right, or [ and ], on the row of tabs go to the tab beside, and PgUp and PgDn go to the
/// tab before or after from anywhere under it; every row of tabs answers them alike.
pub mod TabBar {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static ALONG_TABS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
            forward: &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        },
        name: KeyName::LEFT_RIGHT,
        what: What::MOVE,
    };
    pub static TAB_PAGES: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_TAB_WHAT,
    };
    pub static IN_HELP: &[&Binding] = &[&ALONG_TABS, &TAB_PAGES];
    pub static IN_LEGEND: &[&Binding] = &[&ALONG_TABS, &TAB_PAGES];
    pub static CLASS: KeyClass = KeyClass {
        name: "TabBar",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A value field, the value widgets' keys: [ and ] step the value, ENTER types or chooses it, Space or ENTER turns a
/// toggle over, and Bksp gives it back; every value field answers them alike.
pub mod ValueField {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CLEAR: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::CLEAR);
    pub static ENTER: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::EDIT);
    pub static LESS: Binding = Binding::many(
        &[keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static TOGGLE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE, &TOGGLE, &ENTER, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE, &TOGGLE, &ENTER, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ValueField",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The tree view: Space or Enter opens a closed heading and closes an open one, and PgUp and PgDn go to the heading
/// before or after; every heading that opens and closes answers them alike.
pub mod TreeView {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::CLOSE,
    );
    pub static OPEN: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::OPEN,
    );
    pub static SECTION: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::PAGEUP],
            forward: &[keys::PAGEDOWN],
        },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_SECTION_WHAT,
    };
    pub static IN_HELP: &[&Binding] = &[&OPEN, &CLOSE, &SECTION];
    pub static IN_LEGEND: &[&Binding] = &[&OPEN, &CLOSE, &SECTION];
    pub static CLASS: KeyClass = KeyClass {
        name: "TreeView",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What every dialog has: Esc cancels.
pub mod Dialog {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CANCEL: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CANCEL);
    pub static IN_HELP: &[&Binding] = &[&CANCEL];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL];
    pub static CLASS: KeyClass = KeyClass {
        name: "Dialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A Yes or No question: Left and Right move between the buttons, Enter presses the selected one, and Esc answers No. A
/// The button row widget: Left and Right move between the buttons and ENTER presses the selected one; every row of
/// buttons answers them alike.
pub mod ButtonRow {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static ANSWER: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::ANSWER);
    pub static SELECT: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, What::MOVE);
    pub static IN_HELP: &[&Binding] = &[&SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "ButtonRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker, which searches as you type: Tab completes and Bksp erases once something is typed.
/// The picker widget: Up and Down move among the choices the search keeps, ENTER chooses, typing searches, Bksp erases
/// and Tab completes what is typed; every picker answers them alike.
pub mod Picker {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::CHOOSE);
    pub static COMPLETE: Binding = Binding::one(keys::TAB, KeyName::TAB, What::COMPLETE);
    pub static ERASE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::ERASE);
    pub static MOVE: Binding = Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, What::MOVE);
    pub static SEARCH: Binding =
        Binding::many(keys::SEARCH_TYPES, KeyName::SEARCH_CHARACTERS, What::SEARCH);
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static CLASS: KeyClass = KeyClass {
        name: "Picker",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A list where several choices can be picked: Up and Down move, Space turns one on or off, Enter finishes and Esc cancels.
/// The pick-many widget: Up and Down move, Space turns the choice under the cursor over, and ENTER finishes; every list of
/// several choices answers them alike.
pub mod PickMany {
    use super::{keys, Binding, KeyClass, KeyName, What};
    pub static DONE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::DONE);
    pub static FLIP: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::TOGGLE);
    pub use super::Picker::MOVE;
    pub static IN_HELP: &[&Binding] = &[&MOVE, &FLIP, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &FLIP, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PickMany",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker laid out as a grid, which all four arrows move over and which doesn't search: Tab and Shift+Tab turn its pages.
/// The grid picker widget: the arrows move about the grid and off a page's edge to the next, ENTER chooses, and Tab and
/// Shift+Tab turn the pages; every grid picker answers them alike.
pub mod GridPicker {
    pub use super::Picker::CHOOSE;
    use super::{keys, Binding, KeyClass, KeyName, Keys, What};
    pub static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        What::MOVE,
    );
    pub static OTHER_PAGE: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::SHIFT_TAB],
            forward: &[keys::TAB],
        },
        name: KeyName::TAB_SHIFT_TAB,
        what: What::OTHER_PAGE,
    };
    pub static IN_HELP: &[&Binding] = &[&MOVE, &CHOOSE, &OTHER_PAGE];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &CHOOSE, &OTHER_PAGE];
    pub static CLASS: KeyClass = KeyClass {
        name: "GridPicker",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The keys that do the same job on many pages and belong to no one widget, each written here once with the word
/// its legend shows, and used by every page that offers it.
pub mod Shared {
    use super::{keys, legends, Binding, KeyName, Keys, What};
    pub static OPEN: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::OPEN);
    pub static INTO_TAB: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_TAB_WHAT);
    pub static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub static TO_TABS: Binding = Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TABS_WHAT);
    pub static REMOVE: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::REMOVE);
    pub static RENAME: Binding = Binding::one(keys::F2, KeyName::F2, What::RENAME);
    pub static PRESS: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub static TYPE_DIGITS: Binding = Binding::many(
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
        What::TYPE,
    );
    pub static OPEN_PATTERN: Binding =
        Binding::one(keys::J, KeyName::J, legends::MSG_OPEN_PATTERN_WHAT);
    pub static LESS_OR_DOWN: Binding = Binding::many(
        &[keys::DOWN, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE_OR_UP: Binding = Binding::many(
        &[keys::UP, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
    pub static INSERT_STEP: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_STEP);
    pub static REMOVE_STEP: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_STEP);
    pub static NEXT_CHOICE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::NEXT,
    );
    pub static NEXT_ON_SPACE: Binding = Binding::one(keys::SPACE, KeyName::SPACE, What::NEXT);
    pub static CELL_LENGTH: Binding =
        Binding::one(keys::S, KeyName::S, legends::MSG_CELL_LENGTH_WHAT);
    pub static INSERT_CELL: Binding = Binding::one(keys::I, KeyName::I, What::INSERT_CELL);
    pub static REMOVE_CELL: Binding = Binding::one(keys::D, KeyName::D, What::REMOVE_CELL);
    pub static CLOSE: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::CLOSE);
    pub static ENDS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::HOME],
            forward: &[keys::END],
        },
        name: KeyName::HOME_END,
        what: What::ENDS,
    };
    pub static DEFAULT: Binding = Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, What::DEFAULT);
    pub static TYPE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::TYPE);
    pub static LESS_OR_LEFT: Binding = Binding::many(
        &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        What::LESS,
    );
    pub static MORE_OR_RIGHT: Binding = Binding::many(
        &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        What::MORE,
    );
}

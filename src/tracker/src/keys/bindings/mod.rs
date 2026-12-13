// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of key bindings, and the bindings that several pages and dialogs share.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

use llamatron_strings::labels::PageName;
use llamatron_strings::legends::{self, KeyName, LegendWord};

use crate::keys::constants::keys;

mod arrange;
mod dialogs;
mod frameworks;
mod generators;
mod main;
mod pattern;
mod set;

pub(crate) use arrange::{ArrangePage, ClipPage, ScenePage, TrackEditor};
pub(crate) use dialogs::{
    AboutDialog, ChoiceDialog, ChordDialog, ConfirmDialog, ExportDialog, GridChoiceDialog,
    GroupedChoiceDialog, HelpDialog, ImportDialog, ImportedDialog, KeyswitchDialog,
    KeyswitchMapDialog, MessageDialog, NewPatternDialog, PickManyDialog, PromptDialog, QuitDialog,
    SoundDialog,
};
pub(crate) use frameworks::{FieldPage, ListPage, OneRowEditor, WizardPage};
pub(crate) use generators::{
    ChainEditor, ChordsEditor, GeneratorEditor, GeneratorListPage, GeneratorsPage, GuitarBarEditor,
    OffsetsEditor, StepRowEditor,
};
pub(crate) use main::{MainPage, StartScreen};
pub(crate) use pattern::{
    AccentRow, AccidentalRow, CcRow, ChordRow, ChordScaleRow, CycleRow, DegreeRow, DotRow,
    DrawResetRow, GateRow, GlideRow, GrabRow, InversionRow, KeyswitchSlotRow, KitGrid, NumberRow,
    OctaveRow, PatternEditor, PatternRow, PatternRows, PatternsPage, PianoRoll, RegisterRow,
    SectionRow, SlideRow, StatementRow, TensionRow, TieRow, ToggleRow,
};
pub(crate) use set::{
    DrawsPage, FilePage, GrooveEditor, GroovesPage, InstrumentEditor, MixersPage, NotesPage,
    OpenPage, ScalePage, ScalesPage, SongPage, SongsPage,
};

#[derive(Debug, PartialEq)]
pub(crate) enum Keys {
    One(&'static str),
    Many(&'static [&'static str]),
    Steps { back: &'static [&'static str], forward: &'static [&'static str] },
}

#[derive(Debug, PartialEq)]
pub struct Binding {
    pub(crate) keys: Keys,
    pub(crate) name: &'static str,
    pub(crate) what: &'static str,
}

#[derive(Debug)]
pub struct KeyClass {
    pub(crate) name: &'static str,
    pub(crate) keys: &'static [&'static Binding],
    pub(crate) help_only: &'static [&'static Binding],
}

impl KeyClass {
    pub(crate) fn position(&self, binding: &Binding) -> Option<usize> {
        self.keys.iter().position(|listed| std::ptr::eq(*listed, binding))
    }

    pub(crate) fn is_in_legend(&self, binding: &Binding) -> bool {
        let is_help_only = self.help_only.iter().any(|listed| std::ptr::eq(*listed, binding));
        !is_help_only && self.position(binding).is_some()
    }
}

impl Binding {
    pub(crate) const fn one(key: &'static str, name: &'static str, what: &'static str) -> Binding {
        Binding { keys: Keys::One(key), name, what }
    }

    pub(crate) const fn many(
        keys: &'static [&'static str],
        name: &'static str,
        what: &'static str,
    ) -> Binding {
        Binding { keys: Keys::Many(keys), name, what }
    }
}

pub(crate) mod Page {
    use super::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static ABOUT: Binding = Binding::one(keys::F3, KeyName::F3, LegendWord::ABOUT);
    pub(crate) static BACK: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, LegendWord::BACK);
    pub(crate) static EXPORT: Binding =
        Binding::one(keys::CTRL_X, KeyName::CTRL_X, LegendWord::EXPORT);
    pub(crate) static HELP: Binding = Binding::one(keys::F1, KeyName::F1, LegendWord::HELP);
    pub(crate) static OPEN_SET: Binding =
        Binding::one(keys::CTRL_O, KeyName::CTRL_O, LegendWord::OPEN_SET);
    pub(crate) static QUIT_NOW: Binding =
        Binding::one(keys::CTRL_C, KeyName::CTRL_C, LegendWord::QUIT_NOW);
    pub(crate) static REDO: Binding = Binding::one(keys::CTRL_Y, KeyName::CTRL_Y, LegendWord::REDO);
    pub(crate) static SAVE: Binding = Binding::one(keys::CTRL_S, KeyName::CTRL_S, LegendWord::SAVE);
    pub(crate) static SILENCE: Binding =
        Binding::one(keys::CTRL_T, KeyName::CTRL_T, LegendWord::SILENCE);
    pub(crate) static UNDO: Binding = Binding::one(keys::CTRL_Z, KeyName::CTRL_Z, LegendWord::UNDO);
    pub(crate) static CLASS: KeyClass = KeyClass { name: "Page", keys: &[&BACK], help_only: &[] };
}

pub mod ListCursor {
    use super::{keys, Binding, KeyName, LegendWord};
    pub static CANCEL: Binding = Binding::one(keys::ESCAPE, KeyName::ESCAPE, LegendWord::CANCEL);
    pub use super::Picker::{COMPLETE, ERASE, MOVE};
    pub static KEEP: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::KEEP);
    pub static START: Binding = Binding::one(keys::SLASH, KeyName::SLASH, LegendWord::SEARCH);
    pub use super::Picker::SEARCH as TYPE;
}

pub(crate) mod TabBar {
    use super::{keys, legends, Binding, KeyName, Keys, LegendWord};
    pub(crate) static ALONG_TABS: Binding = Binding {
        keys: Keys::Steps {
            back: &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
            forward: &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        },
        name: KeyName::LEFT_RIGHT,
        what: LegendWord::MOVE,
    };
    pub(crate) static TAB_PAGES: Binding = Binding {
        keys: Keys::Steps { back: &[keys::PAGEUP], forward: &[keys::PAGEDOWN] },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_TAB_WHAT,
    };
}

pub(crate) mod ValueField {
    use super::{keys, Binding, KeyName, LegendWord};
    pub(crate) static CLEAR: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, LegendWord::CLEAR);
    pub(crate) static ENTER: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::EDIT);
    pub(crate) static LESS: Binding =
        Binding::many(&[keys::LEFT_BRACKET, keys::MINUS], KeyName::LEFT_BRACKET, LegendWord::LESS);
    pub(crate) static MORE: Binding = Binding::many(
        &[keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        LegendWord::MORE,
    );
    pub(crate) static TOGGLE: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, LegendWord::TOGGLE);
}

pub(crate) mod TreeView {
    use super::{keys, legends, Binding, KeyClass, KeyName, Keys, LegendWord};
    pub(crate) static CLOSE: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, LegendWord::CLOSE);
    pub(crate) static OPEN: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, LegendWord::OPEN);
    pub(crate) static SECTION: Binding = Binding {
        keys: Keys::Steps { back: &[keys::PAGEUP], forward: &[keys::PAGEDOWN] },
        name: KeyName::PAGE_UP_DOWN,
        what: legends::MSG_NEXT_SECTION_WHAT,
    };
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "TreeView", keys: &[&OPEN, &CLOSE, &SECTION], help_only: &[] };
}

pub(crate) mod Dialog {
    use super::{keys, Binding, KeyName, LegendWord};
    pub(crate) static CANCEL: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, LegendWord::CANCEL);
}

pub(crate) mod ButtonRow {
    use super::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static ANSWER: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::ANSWER);
    pub(crate) static SELECT: Binding =
        Binding::many(&[keys::LEFT, keys::RIGHT], KeyName::LEFT_RIGHT, LegendWord::MOVE);
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "ButtonRow", keys: &[&SELECT, &ANSWER], help_only: &[] };
}

pub(crate) mod Picker {
    use super::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CHOOSE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::CHOOSE);
    pub static COMPLETE: Binding = Binding::one(keys::TAB, KeyName::TAB, LegendWord::COMPLETE);
    pub static ERASE: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, LegendWord::ERASE);
    pub static MOVE: Binding =
        Binding::many(&[keys::UP, keys::DOWN], KeyName::UP_DOWN, LegendWord::MOVE);
    pub static SEARCH: Binding =
        Binding::many(keys::SEARCH_TYPES, KeyName::SEARCH_CHARACTERS, LegendWord::SEARCH);
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "Picker",
        keys: &[&MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE],
        help_only: &[],
    };
}

pub(crate) mod PickMany {
    use super::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static DONE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::DONE);
    pub(crate) static FLIP: Binding = Binding::one(keys::SPACE, KeyName::SPACE, LegendWord::TOGGLE);
    pub(crate) use super::Picker::MOVE;
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "PickMany", keys: &[&MOVE, &FLIP, &DONE], help_only: &[] };
}

pub(crate) mod GridPicker {
    pub(crate) use super::Picker::CHOOSE;
    use super::{keys, Binding, KeyClass, KeyName, Keys, LegendWord};
    pub(crate) static MOVE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN],
        KeyName::ARROWS,
        LegendWord::MOVE,
    );
    pub(crate) static OTHER_PAGE: Binding = Binding {
        keys: Keys::Steps { back: &[keys::SHIFT_TAB], forward: &[keys::TAB] },
        name: KeyName::TAB_SHIFT_TAB,
        what: LegendWord::OTHER_PAGE,
    };
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "GridPicker", keys: &[&MOVE, &CHOOSE, &OTHER_PAGE], help_only: &[] };
}

pub(crate) mod Shared {
    use super::{keys, legends, Binding, KeyName, Keys, LegendWord};
    pub(crate) static OPEN: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::OPEN);
    pub(crate) static INTO_TAB: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_INTO_TAB_WHAT);
    pub(crate) static LISTEN: Binding = Binding::one(keys::L, KeyName::L, legends::MSG_LISTEN_WHAT);
    pub(crate) static STOP_LISTENING: Binding =
        Binding::one(keys::L, KeyName::L, legends::MSG_STOP_LISTENING_WHAT);
    pub(crate) static TO_TABS: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_TO_TABS_WHAT);
    /// ESC on a page whose tabs are the top of its tree: from a panel to the tree, from the tree to the tabs.
    pub(crate) static ESCAPE_TO_LIST: Binding =
        Binding::one(keys::ESCAPE, KeyName::ESCAPE, legends::MSG_TO_LIST_WHAT);
    pub(crate) static ESCAPE_TO_TABS: Binding =
        Binding::one(keys::ESCAPE, KeyName::ESCAPE, legends::MSG_TO_TABS_WHAT);
    pub(crate) static REMOVE: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, LegendWord::REMOVE);
    /// N renames everywhere, and nothing else takes it.
    pub(crate) static RENAME: Binding = Binding::one(keys::N, KeyName::N, LegendWord::RENAME);
    pub(crate) static PRESS: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PRESS_WHAT);
    pub(crate) static TYPE_DIGITS: Binding = Binding::many(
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
        LegendWord::TYPE,
    );
    pub(crate) static OPEN_PATTERN: Binding =
        Binding::one(keys::J, KeyName::J, legends::MSG_OPEN_PATTERN_WHAT);
    pub(crate) static LESS_OR_DOWN: Binding = Binding::many(
        &[keys::DOWN, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        LegendWord::LESS,
    );
    pub(crate) static MORE_OR_UP: Binding = Binding::many(
        &[keys::UP, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        LegendWord::MORE,
    );
    pub(crate) static INSERT_STEP: Binding =
        Binding::one(keys::I, KeyName::I, LegendWord::INSERT_STEP);
    pub(crate) static REMOVE_STEP: Binding =
        Binding::one(keys::D, KeyName::D, LegendWord::REMOVE_STEP);
    pub(crate) static NEXT_CHOICE: Binding =
        Binding::many(&[keys::SPACE, keys::ENTER], KeyName::SPACE_ENTER, LegendWord::NEXT);
    pub(crate) static NEXT_ON_SPACE: Binding =
        Binding::one(keys::SPACE, KeyName::SPACE, LegendWord::NEXT);
    pub(crate) static CELL_LENGTH: Binding =
        Binding::one(keys::S, KeyName::S, legends::MSG_CELL_LENGTH_WHAT);
    pub(crate) static INSERT_CELL: Binding =
        Binding::one(keys::I, KeyName::I, LegendWord::INSERT_CELL);
    pub(crate) static REMOVE_CELL: Binding =
        Binding::one(keys::D, KeyName::D, LegendWord::REMOVE_CELL);
    pub(crate) static CLOSE: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, LegendWord::CLOSE);
    pub(crate) static ENDS: Binding = Binding {
        keys: Keys::Steps { back: &[keys::HOME], forward: &[keys::END] },
        name: KeyName::HOME_END,
        what: LegendWord::ENDS,
    };
    pub(crate) static DEFAULT: Binding =
        Binding::one(keys::BACKSPACE, KeyName::BACKSPACE, LegendWord::DEFAULT);
    pub(crate) static TYPE: Binding = Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::TYPE);
    pub(crate) static LESS_OR_LEFT: Binding = Binding::many(
        &[keys::LEFT, keys::LEFT_BRACKET, keys::MINUS],
        KeyName::LEFT_BRACKET,
        LegendWord::LESS,
    );
    pub(crate) static MORE_OR_RIGHT: Binding = Binding::many(
        &[keys::RIGHT, keys::RIGHT_BRACKET, keys::PLUS, keys::EQUALS],
        KeyName::RIGHT_BRACKET,
        LegendWord::MORE,
    );
}

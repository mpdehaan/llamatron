// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of every dialog.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// A message: Enter or Esc closes it.
pub mod MessageDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding =
        Binding::many(&[keys::ENTER, keys::ESCAPE], KeyName::ENTER, What::CLOSE);
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "MessageDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod ConfirmDialog {
    pub use crate::tables::keybindings::ButtonRow::{ANSWER, SELECT};
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::MessageDialog::CLOSE;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static NO: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::NO);
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "ConfirmDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Quitting with unsaved changes: Left and Right choose a button, Enter presses it, Q quits without saving, S saves and then quits, and Esc cancels.
pub mod QuitDialog {
    pub use crate::tables::keybindings::ButtonRow::ANSWER as PRESS;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::MessageDialog::CLOSE;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static QUIT: Binding =
        Binding::one(keys::Q, KeyName::Q, legends::MSG_QUIT_WITHOUT_SAVING_WHAT);
    pub static SAVE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SAVE_THEN_QUIT_WHAT);
    pub use crate::tables::keybindings::ButtonRow::SELECT;
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &SELECT, &PRESS, &QUIT, &SAVE];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &PRESS];
    pub static CLASS: KeyClass = KeyClass {
        name: "QuitDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The question asked before a set opens with its values corrected: the Yes or No dialog's keys.
pub mod CorrectionsDialog {
    pub use crate::tables::keybindings::ConfirmDialog::{ANSWER, NO, SELECT};
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::MessageDialog::CLOSE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "CorrectionsDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What an import made and what it had to change: Enter or Esc closes it, as its one OK button.
pub mod ImportedDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::MessageDialog::CLOSE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportedDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The MIDI import's dialog of fields: Up and Down pick a field, [ and ] step one, Space or Enter flips a toggle, Enter renames the song, and on the buttons Left and Right choose and Enter presses.
pub mod ImportDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::Shared::LESS_OR_LEFT as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_RIGHT as MORE;
    pub use crate::tables::keybindings::Shared::PRESS;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static RENAME: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::RENAME);
    pub use crate::tables::keybindings::Picker::MOVE as SELECT;
    pub use crate::tables::keybindings::ValueField::TOGGLE;
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Pattern dialog: Up and Down pick a row, [ and ] step the scale length, where Enter is OK, Space or Enter flips the drum toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewPatternDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::Shared::LESS_OR_LEFT as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_RIGHT as MORE;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static OK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_OK_WHAT);
    pub use crate::tables::keybindings::Picker::MOVE as SELECT;
    pub use crate::tables::keybindings::Shared::PRESS;
    pub use crate::tables::keybindings::ValueField::TOGGLE;
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewPatternDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Riff dialog: Up and Down pick a row, [ and ] step a choice, where Enter writes the riff, Space or Enter flips the toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewRiffDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::Picker::MOVE as SELECT;
    pub use crate::tables::keybindings::Shared::LESS_OR_LEFT as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_RIGHT as MORE;
    pub use crate::tables::keybindings::Shared::PRESS;
    pub use crate::tables::keybindings::ValueField::TOGGLE;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static WRITE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_WRITE_RIFF_WHAT);
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewRiffDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A prompt for text: Left and Right move the cursor in it.
pub mod PromptDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as MOVE;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::PickMany::DONE;
    pub use crate::tables::keybindings::Picker::ERASE;
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PromptDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod ChoiceDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::Picker::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The PDF export page: the arrows move, Space or ENTER ticks a page or a track or presses a button, [ and ] step the
pub mod PdfExportPage {
    pub use crate::tables::keybindings::Page::{ABOUT, BACK};
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::CHOOSE,
    );
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub use crate::tables::keybindings::Page::{EXPORT, HELP};
    pub use crate::tables::keybindings::ValueField::LESS;
    pub use crate::tables::keybindings::ValueField::MORE;
    pub static NEXT_PART: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_PART_WHAT);
    pub use crate::tables::keybindings::Page::OPEN_SET;
    pub use crate::tables::keybindings::Page::{QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub use crate::tables::keybindings::Picker::CHOOSE as PICK;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static CLASS: KeyClass = KeyClass {
        name: "PdfExportPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Export dialog: the kinds of export by category, ENTER on MIDI opening a flyout of its kinds, where ENTER exports.
pub mod ExportDialog {
    pub use crate::tables::keybindings::ChoiceDialog::CHOOSE;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CLOSE_FLYOUT: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::BACK);
    pub use crate::tables::keybindings::ChoiceDialog::{COMPLETE, ERASE};
    pub static EXPORT: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EXPORT_WHAT);
    pub use crate::tables::keybindings::ChoiceDialog::{MOVE, SEARCH};
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ExportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker under headings: Space or Enter opens and closes a heading, PgUp and PgDn jump between headings, and typing searches every choice.
pub mod GroupedChoiceDialog {
    pub use crate::tables::keybindings::ChoiceDialog::CHOOSE;
    pub use crate::tables::keybindings::ChoiceDialog::MOVE;
    pub use crate::tables::keybindings::ChoiceDialog::SEARCH;
    pub use crate::tables::keybindings::ChoiceDialog::{COMPLETE, ERASE};
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::TreeView::{CLOSE, OPEN, SECTION};
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static START_SEARCH: Binding = Binding::many(
        keys::SEARCH_STARTS,
        KeyName::SEARCH_CHARACTERS,
        What::SEARCH,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &SECTION,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &SECTION,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GroupedChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Sound dialog: Up and Down move, Space or Enter opens a group's flyout, where Enter takes a sound and Esc or Left closes it; / searches every
pub mod SoundDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::GridPicker::MOVE as MOVE_IN_FLYOUT;
    pub use crate::tables::keybindings::ListPage::SEARCH;
    pub use crate::tables::keybindings::Picker::CHOOSE;
    pub use crate::tables::keybindings::Picker::CHOOSE as TAKE_NOTE;
    pub use crate::tables::keybindings::Picker::COMPLETE;
    pub use crate::tables::keybindings::Picker::ERASE;
    pub use crate::tables::keybindings::Picker::MOVE;
    pub use crate::tables::keybindings::Picker::SEARCH as TYPE;
    pub use crate::tables::keybindings::Shared::CLOSE;
    pub use crate::tables::keybindings::Shared::LISTEN;
    pub use crate::tables::keybindings::Shared::OPEN as FIND;
    pub use crate::tables::keybindings::Shared::STOP_LISTENING;
    pub use crate::tables::keybindings::TreeView::OPEN;
    pub use crate::tables::keybindings::ValueField::LESS as NOTE_LESS;
    pub use crate::tables::keybindings::ValueField::MORE as NOTE_MORE;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static TYPE_NOTE: Binding = Binding::many(
        &[
            keys::A,
            keys::B,
            keys::C,
            keys::D,
            keys::E,
            keys::F,
            keys::G,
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
            keys::HASH,
        ],
        KeyName::NOTE_LETTERS,
        legends::MSG_TYPE_NOTE_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SoundDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod PickManyDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::PickMany::{DONE, FLIP, MOVE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PickManyDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// An instrument's Keyswitch Map: Up and Down move through the ten slots and down to the buttons, Left and Right move between the slot's name and its note, N names the slot, Enter opens its note picker, Bksp empties it, and Esc is CANCEL; OK is Enter on its button.
pub mod KeyswitchMapDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as ALONG_BUTTONS;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::Picker::MOVE;
    pub use crate::tables::keybindings::Shared::CLOSE as CLOSE_PICKER;
    pub use crate::tables::keybindings::ValueField::CLEAR;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static NOTE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PLACE_NOTE_WHAT);
    pub static PICK_NOTE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT],
        KeyName::LEFT_RIGHT,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static PICK_OCTAVE: Binding = Binding::many(
        &[keys::UP, keys::DOWN],
        KeyName::UP_DOWN,
        legends::MSG_KEYSWITCH_OCTAVE_WHAT,
    );
    pub use crate::tables::keybindings::ButtonRow::ANSWER as PRESS;
    pub use crate::tables::keybindings::ListPage::RENAME;
    pub use crate::tables::keybindings::Picker::CHOOSE as TAKE_NOTE;
    pub static TO_NAME: Binding = Binding::one(
        keys::LEFT,
        KeyName::TO_THE_LEFT,
        legends::MSG_KEYSWITCH_NAME_WHAT,
    );
    pub static TO_NOTE: Binding = Binding::one(
        keys::RIGHT,
        KeyName::TO_THE_RIGHT,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchMapDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Row dialog, one row of numbers: Left and Right move, [ and ] change the number, I inserts a cell and D removes one, Bksp puts back the usual row, Enter is OK and Esc is CANCEL.
pub mod RowDialog {
    pub use crate::tables::keybindings::ButtonRow::SELECT as MOVE;
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::PickMany::DONE;
    pub use crate::tables::keybindings::Shared::INSERT_CELL;
    pub use crate::tables::keybindings::Shared::LESS_OR_DOWN as LESS;
    pub use crate::tables::keybindings::Shared::MORE_OR_UP as MORE;
    pub use crate::tables::keybindings::Shared::REMOVE_CELL;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static USUAL: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_USUAL_ROW_WHAT,
    );
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "RowDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The dialog that picks a step's keyswitches: Up and Down move, Space turns the slot under the cursor on or off, a digit turns its slot on or off, Enter is OK and Esc is CANCEL, the two shown as buttons.
pub mod KeyswitchDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::PickManyDialog::{DONE, FLIP, MOVE};
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static TOGGLE_SLOT: Binding = Binding::many(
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
        What::TOGGLE,
    );
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord dialog, three lists side by side: the arrows move, Tab goes to the next list, Space turns a tension on or off, Space or Enter on a category of scales opens its flyout, where Enter picks, and Enter elsewhere takes the chord.
pub mod ChordDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::GridPicker::MOVE;
    pub use crate::tables::keybindings::PickMany::FLIP;
    pub use crate::tables::keybindings::Picker::CHOOSE;
    pub use crate::tables::keybindings::Shared::CLOSE as CLOSE_FLYOUT;
    use crate::tables::keybindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static NEXT_LIST: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_LIST_WHAT);
    pub use crate::tables::keybindings::TreeView::OPEN;
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

pub mod GridChoiceDialog {
    pub use crate::tables::keybindings::ChoiceDialog::SEARCH;
    pub use crate::tables::keybindings::ChoiceDialog::{COMPLETE, ERASE};
    pub use crate::tables::keybindings::Dialog::CANCEL;
    pub use crate::tables::keybindings::GridPicker::{CHOOSE, MOVE, OTHER_PAGE};
    use crate::tables::keybindings::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static CLASS: KeyClass = KeyClass {
        name: "GridChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The F1 dialog: Tab, Left and Right turn between its two panels, and F1 closes it like Enter and Esc, off the legend.
pub mod HelpDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::F1],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "HelpDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The About dialog: Enter or Esc closes it.
pub mod AboutDialog {
    pub use crate::tables::keybindings::Dialog::CANCEL;
    use crate::tables::keybindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "AboutDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

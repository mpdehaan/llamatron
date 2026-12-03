// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the dialogs.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub mod MessageDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding =
        Binding::many(&[keys::ENTER, keys::ESCAPE], KeyName::ENTER, What::CLOSE);
    pub static CLASS: KeyClass = KeyClass {
        name: "MessageDialog",
        keys: &[&CLOSE],
        help_only: &[],
    };
}

pub mod ConfirmDialog {
    pub use crate::keys::bindings::ButtonRow::{ANSWER, SELECT};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static NO: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::NO);
    pub static CLASS: KeyClass = KeyClass {
        name: "ConfirmDialog",
        keys: &[&NO, &SELECT, &ANSWER],
        help_only: &[],
    };
}

pub mod QuitDialog {
    pub use crate::keys::bindings::ButtonRow::ANSWER as PRESS;
    pub use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static QUIT: Binding =
        Binding::one(keys::Q, KeyName::Q, legends::MSG_QUIT_WITHOUT_SAVING_WHAT);
    pub static SAVE: Binding = Binding::one(keys::S, KeyName::S, legends::MSG_SAVE_THEN_QUIT_WHAT);
    pub use crate::keys::bindings::ButtonRow::SELECT;
    pub static CLASS: KeyClass = KeyClass {
        name: "QuitDialog",
        keys: &[&CANCEL, &SELECT, &PRESS, &QUIT, &SAVE],
        help_only: &[&CANCEL, &QUIT, &SAVE],
    };
}

pub mod CorrectionsDialog {
    pub use crate::keys::bindings::ConfirmDialog::{ANSWER, NO, SELECT};
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "CorrectionsDialog",
        keys: &[&NO, &SELECT, &ANSWER],
        help_only: &[],
    };
}

pub mod ImportedDialog {
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::MessageDialog::CLOSE;
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportedDialog",
        keys: &[&CLOSE],
        help_only: &[],
    };
}

pub mod ImportDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::Shared::{LESS_OR_LEFT as LESS, MORE_OR_RIGHT as MORE, PRESS};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static RENAME: Binding = Binding::one(keys::ENTER, KeyName::ENTER, What::RENAME);
    pub use crate::keys::bindings::Picker::MOVE as SELECT;
    pub use crate::keys::bindings::ValueField::TOGGLE;
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportDialog",
        keys: &[
            &CANCEL,
            &SELECT,
            &CHOOSE_BUTTON,
            &LESS,
            &MORE,
            &TOGGLE,
            &RENAME,
            &PRESS,
        ],
        help_only: &[],
    };
}

pub mod NewPatternDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::Shared::{LESS_OR_LEFT as LESS, MORE_OR_RIGHT as MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static OK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_OK_WHAT);
    pub use crate::keys::bindings::Picker::MOVE as SELECT;
    pub use crate::keys::bindings::Shared::PRESS;
    pub use crate::keys::bindings::ValueField::TOGGLE;
    pub static CLASS: KeyClass = KeyClass {
        name: "NewPatternDialog",
        keys: &[
            &CANCEL,
            &SELECT,
            &CHOOSE_BUTTON,
            &LESS,
            &MORE,
            &TOGGLE,
            &OK,
            &PRESS,
        ],
        help_only: &[],
    };
}

pub mod NewRiffDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::Picker::MOVE as SELECT;
    pub use crate::keys::bindings::Shared::{LESS_OR_LEFT as LESS, MORE_OR_RIGHT as MORE, PRESS};
    pub use crate::keys::bindings::ValueField::TOGGLE;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static WRITE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_WRITE_RIFF_WHAT);
    pub static CLASS: KeyClass = KeyClass {
        name: "NewRiffDialog",
        keys: &[
            &CANCEL,
            &SELECT,
            &CHOOSE_BUTTON,
            &LESS,
            &MORE,
            &TOGGLE,
            &WRITE,
            &PRESS,
        ],
        help_only: &[],
    };
}

pub mod PromptDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PickMany::DONE;
    pub use crate::keys::bindings::Picker::ERASE;
    pub static CLASS: KeyClass = KeyClass {
        name: "PromptDialog",
        keys: &[&CANCEL, &MOVE, &DONE, &ERASE],
        help_only: &[],
    };
}

pub mod ChoiceDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::Picker::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    pub static CLASS: KeyClass = KeyClass {
        name: "ChoiceDialog",
        keys: &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE],
        help_only: &[],
    };
}

pub mod PdfExportPage {
    pub use crate::keys::bindings::Page::BACK;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CHOOSE: Binding = Binding::many(
        &[keys::SPACE, keys::ENTER],
        KeyName::SPACE_ENTER,
        What::CHOOSE,
    );
    pub use crate::keys::bindings::GridPicker::MOVE;
    pub use crate::keys::bindings::ValueField::{LESS, MORE};
    pub static NEXT_PART: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_PART_WHAT);
    pub use crate::keys::bindings::Picker::CHOOSE as PICK;
    pub static CLASS: KeyClass = KeyClass {
        name: "PdfExportPage",
        keys: &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART],
        help_only: &[],
    };
}

pub mod ExportDialog {
    pub use crate::keys::bindings::ChoiceDialog::CHOOSE;
    pub use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, What};
    pub static CLOSE_FLYOUT: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, What::BACK);
    pub use crate::keys::bindings::ChoiceDialog::{COMPLETE, ERASE};
    pub static EXPORT: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EXPORT_WHAT);
    pub use crate::keys::bindings::ChoiceDialog::{MOVE, SEARCH};
    pub static CLASS: KeyClass = KeyClass {
        name: "ExportDialog",
        keys: &[
            &CANCEL,
            &CLOSE_FLYOUT,
            &MOVE,
            &CHOOSE,
            &EXPORT,
            &SEARCH,
            &ERASE,
            &COMPLETE,
        ],
        help_only: &[],
    };
}

pub mod GroupedChoiceDialog {
    pub use crate::keys::bindings::ChoiceDialog::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::TreeView::{CLOSE, OPEN, SECTION};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static START_SEARCH: Binding = Binding::many(
        keys::SEARCH_STARTS,
        KeyName::SEARCH_CHARACTERS,
        What::SEARCH,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "GroupedChoiceDialog",
        keys: &[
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
        ],
        help_only: &[],
    };
}

pub mod SoundDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::GridPicker::MOVE as MOVE_IN_FLYOUT;
    pub use crate::keys::bindings::ListPage::SEARCH;
    pub use crate::keys::bindings::Picker::{
        CHOOSE, CHOOSE as TAKE_NOTE, COMPLETE, ERASE, MOVE, SEARCH as TYPE,
    };
    pub use crate::keys::bindings::Shared::{CLOSE, LISTEN, OPEN as FIND, STOP_LISTENING};
    pub use crate::keys::bindings::TreeView::OPEN;
    pub use crate::keys::bindings::ValueField::{LESS as NOTE_LESS, MORE as NOTE_MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub static CLASS: KeyClass = KeyClass {
        name: "SoundDialog",
        keys: &[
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
        ],
        help_only: &[],
    };
}

pub mod PickManyDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub use crate::keys::bindings::PickMany::{DONE, FLIP, MOVE};
    pub static CLASS: KeyClass = KeyClass {
        name: "PickManyDialog",
        keys: &[&CANCEL, &MOVE, &FLIP, &DONE],
        help_only: &[],
    };
}

pub mod KeyswitchMapDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as ALONG_BUTTONS;
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::Picker::MOVE;
    pub use crate::keys::bindings::Shared::CLOSE as CLOSE_PICKER;
    pub use crate::keys::bindings::ValueField::CLEAR;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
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
    pub use crate::keys::bindings::ButtonRow::ANSWER as PRESS;
    pub use crate::keys::bindings::ListPage::RENAME;
    pub use crate::keys::bindings::Picker::CHOOSE as TAKE_NOTE;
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
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchMapDialog",
        keys: &[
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
        ],
        help_only: &[],
    };
}

pub mod RowDialog {
    pub use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::PickMany::DONE;
    pub use crate::keys::bindings::Shared::{
        INSERT_CELL, LESS_OR_DOWN as LESS, MORE_OR_UP as MORE, REMOVE_CELL,
    };
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static USUAL: Binding = Binding::one(
        keys::BACKSPACE,
        KeyName::BACKSPACE,
        legends::MSG_USUAL_ROW_WHAT,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "RowDialog",
        keys: &[
            &CANCEL,
            &MOVE,
            &LESS,
            &MORE,
            &INSERT_CELL,
            &REMOVE_CELL,
            &USUAL,
            &DONE,
        ],
        help_only: &[],
    };
}

pub mod KeyswitchDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::PickManyDialog::{DONE, FLIP, MOVE};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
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
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchDialog",
        keys: &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE],
        help_only: &[],
    };
}

pub mod ChordDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::GridPicker::MOVE;
    pub use crate::keys::bindings::PickMany::FLIP;
    pub use crate::keys::bindings::Picker::CHOOSE;
    pub use crate::keys::bindings::Shared::CLOSE as CLOSE_FLYOUT;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub static NEXT_LIST: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_LIST_WHAT);
    pub use crate::keys::bindings::TreeView::OPEN;
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordDialog",
        keys: &[
            &CANCEL,
            &CLOSE_FLYOUT,
            &MOVE,
            &NEXT_LIST,
            &FLIP,
            &OPEN,
            &CHOOSE,
        ],
        help_only: &[],
    };
}

pub mod GridChoiceDialog {
    pub use crate::keys::bindings::Dialog::CANCEL;
    pub use crate::keys::bindings::GridPicker::{CHOOSE, MOVE, OTHER_PAGE};
    use crate::keys::bindings::KeyClass;
    pub static CLASS: KeyClass = KeyClass {
        name: "GridChoiceDialog",
        keys: &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE],
        help_only: &[],
    };
}

pub mod HelpDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::F1],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "HelpDialog",
        keys: &[&CLOSE],
        help_only: &[],
    };
}

pub mod AboutDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, What};
    pub static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE],
        KeyName::ENTER_ESCAPE,
        What::CLOSE,
    );
    pub static CLASS: KeyClass = KeyClass {
        name: "AboutDialog",
        keys: &[&CLOSE],
        help_only: &[],
    };
}

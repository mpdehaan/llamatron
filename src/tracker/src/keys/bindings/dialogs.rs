// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key bindings of the dialogs.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

pub(crate) mod MessageDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CLOSE: Binding =
        Binding::many(&[keys::ENTER, keys::ESCAPE], KeyName::ENTER, LegendWord::CLOSE);
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "MessageDialog", keys: &[&CLOSE], help_only: &[] };
}

pub(crate) mod ConfirmDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::{ANSWER, SELECT};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static NO: Binding = Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, LegendWord::NO);
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "ConfirmDialog", keys: &[&NO, &SELECT, &ANSWER], help_only: &[] };
}

pub(crate) mod QuitDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::ANSWER as PRESS;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static QUIT: Binding =
        Binding::one(keys::Q, KeyName::Q, legends::MSG_QUIT_WITHOUT_SAVING_WHAT);
    pub(crate) static SAVE: Binding =
        Binding::one(keys::S, KeyName::S, legends::MSG_SAVE_THEN_QUIT_WHAT);
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "QuitDialog",
        keys: &[&CANCEL, &SELECT, &PRESS, &QUIT, &SAVE],
        help_only: &[&CANCEL, &QUIT, &SAVE],
    };
}

pub(crate) mod ImportedDialog {
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::MessageDialog::CLOSE;
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "ImportedDialog", keys: &[&CLOSE], help_only: &[] };
}

pub(crate) mod ImportDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::Shared::{
        LESS_OR_LEFT as LESS, MORE_OR_RIGHT as MORE, PRESS,
    };
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static RENAME: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, LegendWord::RENAME);
    pub(crate) use crate::keys::bindings::Picker::MOVE as SELECT;
    pub(crate) use crate::keys::bindings::ValueField::{CLEAR, TOGGLE};
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ImportDialog",
        keys: &[&CANCEL, &SELECT, &CHOOSE_BUTTON, &LESS, &MORE, &TOGGLE, &CLEAR, &RENAME, &PRESS],
        help_only: &[],
    };
}

pub(crate) mod NewPatternDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as CHOOSE_BUTTON;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::Shared::{LESS_OR_LEFT as LESS, MORE_OR_RIGHT as MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static OK: Binding = Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_OK_WHAT);
    pub(crate) use crate::keys::bindings::Picker::MOVE as SELECT;
    pub(crate) use crate::keys::bindings::Shared::PRESS;
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "NewPatternDialog",
        keys: &[&CANCEL, &SELECT, &CHOOSE_BUTTON, &LESS, &MORE, &CLEAR, &OK, &PRESS],
        help_only: &[],
    };
}

pub(crate) mod PromptDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as MOVE;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PickMany::DONE;
    pub(crate) use crate::keys::bindings::Picker::ERASE;
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "PromptDialog", keys: &[&CANCEL, &MOVE, &DONE, &ERASE], help_only: &[] };
}

pub(crate) mod ChoiceDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::Picker::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ChoiceDialog",
        keys: &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE],
        help_only: &[],
    };
}

pub(crate) mod ExportDialog {
    pub(crate) use crate::keys::bindings::ChoiceDialog::CHOOSE;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CLOSE_FLYOUT: Binding =
        Binding::many(&[keys::ESCAPE], KeyName::ESCAPE, LegendWord::BACK);
    pub(crate) use crate::keys::bindings::ChoiceDialog::{COMPLETE, ERASE};
    pub(crate) static EXPORT: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_EXPORT_WHAT);
    pub(crate) use crate::keys::bindings::ChoiceDialog::{MOVE, SEARCH};
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ExportDialog",
        keys: &[&CANCEL, &CLOSE_FLYOUT, &MOVE, &CHOOSE, &EXPORT, &SEARCH, &ERASE, &COMPLETE],
        help_only: &[],
    };
}

pub(crate) mod GroupedChoiceDialog {
    pub(crate) use crate::keys::bindings::ChoiceDialog::{CHOOSE, COMPLETE, ERASE, MOVE, SEARCH};
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::TreeView::{CLOSE, OPEN, SECTION};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static START_SEARCH: Binding =
        Binding::many(keys::SEARCH_STARTS, KeyName::SEARCH_CHARACTERS, LegendWord::SEARCH);
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod SoundDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::GridPicker::MOVE as MOVE_IN_FLYOUT;
    pub(crate) use crate::keys::bindings::ListPage::SEARCH;
    pub(crate) use crate::keys::bindings::Picker::{
        CHOOSE, CHOOSE as TAKE_NOTE, COMPLETE, ERASE, MOVE, SEARCH as TYPE,
    };
    pub(crate) use crate::keys::bindings::Shared::{CLOSE, LISTEN, OPEN as FIND, STOP_LISTENING};
    pub(crate) use crate::keys::bindings::TreeView::OPEN;
    pub(crate) use crate::keys::bindings::ValueField::{LESS as NOTE_LESS, MORE as NOTE_MORE};
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static TYPE_NOTE: Binding = Binding::many(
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
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod PickManyDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    use crate::keys::bindings::KeyClass;
    pub(crate) use crate::keys::bindings::PickMany::{DONE, FLIP, MOVE};
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "PickManyDialog", keys: &[&CANCEL, &MOVE, &FLIP, &DONE], help_only: &[] };
}

pub(crate) mod KeyswitchMapDialog {
    pub(crate) use crate::keys::bindings::ButtonRow::SELECT as ALONG_BUTTONS;
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::Picker::MOVE;
    pub(crate) use crate::keys::bindings::Shared::CLOSE as CLOSE_PICKER;
    pub(crate) use crate::keys::bindings::ValueField::CLEAR;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static NOTE: Binding =
        Binding::one(keys::ENTER, KeyName::ENTER, legends::MSG_PLACE_NOTE_WHAT);
    pub(crate) static PICK_NOTE: Binding = Binding::many(
        &[keys::LEFT, keys::RIGHT],
        KeyName::LEFT_RIGHT,
        legends::MSG_PLACE_NOTE_WHAT,
    );
    pub(crate) static PICK_OCTAVE: Binding = Binding::many(
        &[keys::UP, keys::DOWN],
        KeyName::UP_DOWN,
        legends::MSG_KEYSWITCH_OCTAVE_WHAT,
    );
    pub(crate) use crate::keys::bindings::ButtonRow::ANSWER as PRESS;
    pub(crate) use crate::keys::bindings::ListPage::RENAME;
    pub(crate) use crate::keys::bindings::Picker::CHOOSE as TAKE_NOTE;
    pub(crate) static TO_NAME: Binding =
        Binding::one(keys::LEFT, KeyName::TO_THE_LEFT, legends::MSG_KEYSWITCH_NAME_WHAT);
    pub(crate) static TO_NOTE: Binding =
        Binding::one(keys::RIGHT, KeyName::TO_THE_RIGHT, legends::MSG_PLACE_NOTE_WHAT);
    pub(crate) static CLASS: KeyClass = KeyClass {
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

pub(crate) mod KeyswitchDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::PickManyDialog::{DONE, FLIP, MOVE};
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static TOGGLE_SLOT: Binding = Binding::many(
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
        LegendWord::TOGGLE,
    );
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "KeyswitchDialog",
        keys: &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE],
        help_only: &[],
    };
}

pub(crate) mod ChordDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::GridPicker::MOVE;
    pub(crate) use crate::keys::bindings::PickMany::FLIP;
    pub(crate) use crate::keys::bindings::Picker::CHOOSE;
    pub(crate) use crate::keys::bindings::Shared::CLOSE as CLOSE_FLYOUT;
    use crate::keys::bindings::{keys, legends, Binding, KeyClass, KeyName};
    pub(crate) static NEXT_LIST: Binding =
        Binding::one(keys::TAB, KeyName::TAB, legends::MSG_NEXT_LIST_WHAT);
    pub(crate) use crate::keys::bindings::TreeView::OPEN;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "ChordDialog",
        keys: &[&CANCEL, &CLOSE_FLYOUT, &MOVE, &NEXT_LIST, &FLIP, &OPEN, &CHOOSE],
        help_only: &[],
    };
}

pub(crate) mod GridChoiceDialog {
    pub(crate) use crate::keys::bindings::Dialog::CANCEL;
    pub(crate) use crate::keys::bindings::GridPicker::{CHOOSE, MOVE, OTHER_PAGE};
    use crate::keys::bindings::KeyClass;
    pub(crate) static CLASS: KeyClass = KeyClass {
        name: "GridChoiceDialog",
        keys: &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE],
        help_only: &[],
    };
}

pub(crate) mod HelpDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CLOSE: Binding = Binding::many(
        &[keys::ENTER, keys::ESCAPE, keys::F1],
        KeyName::ENTER_ESCAPE,
        LegendWord::CLOSE,
    );
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "HelpDialog", keys: &[&CLOSE], help_only: &[] };
}

pub(crate) mod AboutDialog {
    use crate::keys::bindings::{keys, Binding, KeyClass, KeyName, LegendWord};
    pub(crate) static CLOSE: Binding =
        Binding::many(&[keys::ENTER, keys::ESCAPE], KeyName::ENTER_ESCAPE, LegendWord::CLOSE);
    pub(crate) static CLASS: KeyClass =
        KeyClass { name: "AboutDialog", keys: &[&CLOSE], help_only: &[] };
}

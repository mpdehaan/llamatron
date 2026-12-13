// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a new pattern's kind, and the scale length of a normal one.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::settings::Settings;
use llamatron_model::objects::pattern::{MAX_SCALE_LENGTH, MIN_SCALE_LENGTH, SCALE_LENGTH};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_strings::messages;

use crate::fields::dialog_fields::DialogFields;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{LocalObject, LocalObjectTarget};
use crate::keybindings::{KeyClass, NewPatternDialog as Keys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place, StepWay};
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

const OK_BUTTON: usize = 0;
/// The scale length a new pattern starts with.
const NEW_PATTERN_SCALE_LENGTH: i64 = 7;

/// Takes the pattern's kind, and its scale length, which is None for a pattern of drums or any scale.
pub(crate) type OnKindChosen = dyn Fn(&mut App, TrackType, Option<i64>);

/// The pattern about to be made: its scale length, any where left out and none for drums, and its kind.
#[derive(Clone)]
pub struct NewPattern {
    settings: Settings,
}

impl NewPattern {
    fn new() -> NewPattern {
        let mut pattern = NewPattern { settings: Settings::default() };
        // The program's own value, a new pattern's scale length, so a refusal is not guarded against.
        let _ = pattern.set(&SCALE_LENGTH, Some(NEW_PATTERN_SCALE_LENGTH));
        pattern
    }

    /// The scale length the pattern is written for: None for any scale, and for drums, which have none.
    fn scale_length(&self) -> Option<i64> {
        self.own(&SCALE_LENGTH).filter(|_| !self.get(&TRACK_TYPE).is_drum())
    }
}

impl HasSettings for NewPattern {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for NewPattern {
    fn of(settings: Settings) -> NewPattern {
        NewPattern { settings }
    }

    fn layout() -> ObjectLayout<NewPattern> {
        let scale_length =
            ObjectSetting::of(&SCALE_LENGTH).offering(scale_lengths).locked(drums_lock);
        let kind = ObjectSetting::of(&TRACK_TYPE);
        ObjectLayout::column(messages::MSG_NEW_PATTERN_TITLE, vec![scale_length, kind])
    }
}

impl LocalObject for NewPattern {
    fn setting_specs() -> &'static [SettingSpec<LocalObjectTarget<NewPattern>>] {
        &SETTINGS
    }
}

static SETTINGS: [SettingSpec<LocalObjectTarget<NewPattern>>; 1] = [SettingSpec {
    none_label: Some(marks::MSG_ANY_SCALE_LENGTH),
    ..SettingSpec::hints(SCALE_LENGTH.id())
}];

fn scale_lengths(_pattern: &NewPattern, _around: &()) -> Vec<LabeledChoice> {
    let length = |length: i64| LabeledChoice::of(PlainValue::Whole(length), length.to_string());
    (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).map(length).collect()
}

fn drums_lock(pattern: &NewPattern, _around: &()) -> Option<&'static str> {
    pattern.get(&TRACK_TYPE).is_drum().then_some(marks::MSG_BLOCKED_CELL)
}

pub(crate) struct NewPatternDialog {
    fields: DialogFields<NewPattern>,
    row: usize,
    button: usize,
    then: Box<OnKindChosen>,
}

impl NewPatternDialog {
    pub(crate) fn new(then: Box<OnKindChosen>) -> NewPatternDialog {
        NewPatternDialog {
            fields: DialogFields::holding(NewPattern::new()),
            row: 0,
            button: OK_BUTTON,
            then,
        }
    }

    fn can_step(&self, app: &App) -> bool {
        self.fields.can_step(app, self.row)
    }

    fn can_clear(&self, app: &App) -> bool {
        self.fields.clearing(app, self.row).is_some()
    }

    fn accept(&mut self, app: &mut App) {
        app.go_back();
        let pattern = self.fields.object();
        (self.then)(app, pattern.get(&TRACK_TYPE), pattern.scale_length());
    }

    fn lines(&self, app: &App) -> Vec<Text> {
        let mut lines = self.fields.lines(app, Some(self.row));
        lines.push(Text::default());
        let selected = self.on_buttons(app).then_some(self.button);
        lines.extend(ButtonRow::named(labels::MSG_NEW_PATTERN_BUTTONS, selected).boxed_lines());
        lines
    }
}

impl HasKeyClass for NewPatternDialog {
    fn name(&self) -> &'static str {
        "NewPatternDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for NewPatternDialog {
    /// The dialog's keys, `Bksp` saying what it does to the field under the cursor.
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let clearing = self.fields.clearing(app, self.row);
        let said = |item: KeyItem| match clearing.filter(|_| item.is(&Keys::CLEAR)) {
            Some(clearing) => item.saying(clearing.word()),
            None => item,
        };
        KEYS.keys(self, app).into_iter().map(said).collect()
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for NewPatternDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(
            messages::MSG_NEW_PATTERN_TITLE,
            TitleKind::Confirm,
            &|_| self.lines(app),
            &keys,
        )
        .drawn(width)
    }
}

static KEYS: KeyTable<NewPatternDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry { binding: &Keys::CANCEL, when: always, action: |_, app, _| app.go_back() },
        KeyEntry {
            binding: &Keys::SELECT,
            when: always,
            action: |dialog, app, press| dialog.move_cursor(app, press.key),
        },
        KeyEntry {
            binding: &Keys::LESS,
            when: NewPatternDialog::can_step,
            action: |dialog, app, _| dialog.fields.step(app, dialog.row, StepWay::Back),
        },
        KeyEntry {
            binding: &Keys::MORE,
            when: NewPatternDialog::can_step,
            action: |dialog, app, _| dialog.fields.step(app, dialog.row, StepWay::Forward),
        },
        KeyEntry {
            binding: &Keys::CLEAR,
            when: NewPatternDialog::can_clear,
            action: |dialog, app, _| dialog.fields.clear(app, dialog.row),
        },
        KeyEntry {
            binding: &Keys::OK,
            when: |dialog, app| !dialog.on_buttons(app),
            action: |dialog, app, _| dialog.accept(app),
        },
        KeyEntry {
            binding: &Keys::CHOOSE_BUTTON,
            when: NewPatternDialog::on_buttons,
            action: |dialog, _, press| dialog.choose_button(press.key),
        },
        KeyEntry {
            binding: &Keys::PRESS,
            when: NewPatternDialog::on_buttons,
            action: |dialog, app, _| dialog.press_button(app),
        },
    ],
};

impl NewPatternDialog {
    /// The buttons stand on the row after the fields.
    fn on_buttons(&self, app: &App) -> bool {
        self.row == self.fields.fields(app).len()
    }

    fn move_cursor(&mut self, app: &App, key: &str) {
        let rows = self.fields.fields(app).len() + 1;
        self.row = stepped_place(self.row, rows, arrow_step(key));
    }

    fn choose_button(&mut self, key: &str) {
        let buttons = labels::MSG_NEW_PATTERN_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    fn press_button(&mut self, app: &mut App) {
        if self.button == OK_BUTTON {
            self.accept(app);
        } else {
            app.go_back();
        }
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks for a new pattern's kind, and the scale length of a normal one.

use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::limits::{
    MAX_SCALE_LENGTH, MIN_SCALE_LENGTH, NEW_PATTERN_SCALE_LENGTH,
};
use llamatron_strings::{labels, marks, messages};

use crate::fields::setting_specs::track::kind_name;
use crate::keybindings::{KeyClass, NewPatternDialog as Keys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place, Step};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::{cell_width, Text};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::{Settable, SettingLine};
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

const FIELDS: usize = 2;

const SCALE_LENGTH: usize = 0;
const KIND: usize = 1;
const BUTTONS: usize = 2;
const ROWS: usize = 3;
const OK_BUTTON: usize = 0;
const LABEL_PADDING: usize = 4;
const KINDS: [TrackKind; 3] = [TrackKind::Normal, TrackKind::Drum, TrackKind::Kit];

/// Takes the pattern's kind, and its scale length, which is None for a pattern of drums or any scale.
pub type KindChosen = dyn Fn(&mut App, TrackKind, Option<i64>);

pub struct NewPatternDialog {
    scale_length: Option<i64>,
    kind: TrackKind,
    row: usize,
    button: usize,
    then: Box<KindChosen>,
}

impl NewPatternDialog {
    pub fn new(then: Box<KindChosen>) -> NewPatternDialog {
        NewPatternDialog {
            scale_length: Some(NEW_PATTERN_SCALE_LENGTH),
            kind: TrackKind::Normal,
            row: SCALE_LENGTH,
            button: OK_BUTTON,
            then,
        }
    }

    fn lengths() -> Vec<Option<i64>> {
        std::iter::once(None)
            .chain((MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).map(Some))
            .collect()
    }

    fn can_step(&self, _app: &App) -> bool {
        self.row == KIND || (self.row == SCALE_LENGTH && !self.kind.is_drum())
    }

    fn step(&mut self, step: Step) {
        if self.row == KIND {
            let place = KINDS.iter().position(|kind| *kind == self.kind);
            self.kind = KINDS[stepped_place(place.unwrap_or(0), KINDS.len(), step)];
            return;
        }
        let lengths = Self::lengths();
        let place = lengths
            .iter()
            .position(|length| *length == self.scale_length)
            .unwrap_or(0);
        self.scale_length = lengths[stepped_place(place, lengths.len(), step)];
    }

    fn accept(&mut self, app: &mut App) {
        app.go_back();
        let length = self.scale_length.filter(|_| !self.kind.is_drum());
        (self.then)(app, self.kind, length);
    }

    fn values(&self) -> [String; FIELDS] {
        let length = self
            .scale_length
            .map_or(marks::MSG_ANY_SCALE_LENGTH.to_string(), |length| {
                length.to_string()
            });
        let shown = if self.kind.is_drum() {
            marks::MSG_BLOCKED_CELL.to_string()
        } else {
            length
        };
        [shown, kind_name(self.kind).to_string()]
    }

    fn lines(&self) -> Vec<Text> {
        let labels = [labels::MSG_SCALE_LENGTH_LABEL, labels::MSG_KIND_LABEL];
        let width = labels
            .iter()
            .map(|label| cell_width(label))
            .max()
            .unwrap_or(0)
            + LABEL_PADDING;
        let mut lines = Vec::new();
        for (row, (label, value)) in labels.iter().zip(self.values()).enumerate() {
            let settable = if row == SCALE_LENGTH && self.kind.is_drum() {
                Settable::Not
            } else {
                Settable::Yes
            };
            let setting = SettingLine {
                label: label.to_string(),
                label_width: width,
                value,
                has_cursor: row == self.row,
                chooses: false,
                settable,
            };
            lines.push(setting.line());
        }
        lines.push(Text::default());
        let selected = (self.row == BUTTONS).then_some(self.button);
        lines.extend(ButtonRow::named(labels::MSG_NEW_PATTERN_BUTTONS, selected).boxed_lines());
        lines
    }
}

impl Named for NewPatternDialog {
    fn name(&self) -> &'static str {
        "NewPatternDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for NewPatternDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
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
            &|_| self.lines(),
            &keys,
        )
        .drawn(width)
    }
}

static KEYS: KeyTable<NewPatternDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::SELECT,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &Keys::LESS,
            when: NewPatternDialog::can_step,
            action: |dialog, _, _| dialog.step(Step::Back),
        },
        KeyEntry {
            binding: &Keys::MORE,
            when: NewPatternDialog::can_step,
            action: |dialog, _, _| dialog.step(Step::Forward),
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
    fn on_buttons(&self, _app: &App) -> bool {
        self.row == BUTTONS
    }

    fn move_cursor(&mut self, key: &str) {
        self.row = stepped_place(self.row, ROWS, arrow_step(key));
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

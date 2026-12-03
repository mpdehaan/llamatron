// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The New Pattern dialog: asks what kind of pattern to make, one written for a
//! scale of so many notes or a drum pattern. Up and Down move between the Scale length, the Drum pattern toggle and the row
//! of buttons. On the Scale length [ and ] step the number, any scale below the fewest notes, and ENTER is OK; on the
//! toggle Space or ENTER flips it, and a drum pattern has no scale length, so that row then shows the blocked cell's mark;
//! on the buttons Left and Right choose and ENTER presses. ESC cancels.

use llamatron_model::schema::tables::limits::{
    MAX_SCALE_LENGTH, MIN_SCALE_LENGTH, NEW_PATTERN_SCALE_LENGTH,
};
use llamatron_strings::{labels, marks, messages};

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

/// The dialog's fields, its scale length and its drum switch.
const FIELDS: usize = 2;

/// The rows the cursor moves over, in the order drawn.
const SCALE_LENGTH: usize = 0;
const DRUM: usize = 1;
const BUTTONS: usize = 2;
const ROWS: usize = 3;
/// The buttons, in the order drawn.
const OK_BUTTON: usize = 0;
/// What pads the labels past the longest.
const LABEL_ROOM: usize = 4;

/// What takes the kind of pattern chosen: whether it is a drum pattern, and the scale length of one that is not, None
/// for any scale.
pub type KindChosen = dyn Fn(&mut App, bool, Option<i64>);

/// Asks for a new pattern's scale length, or whether it is a drum pattern, and hands the kind on, or nothing when
/// canceled.
pub struct NewPatternDialog {
    scale_length: Option<i64>,
    drum: bool,
    row: usize,
    button: usize,
    then: Box<KindChosen>,
}

impl NewPatternDialog {
    pub fn new(then: Box<KindChosen>) -> NewPatternDialog {
        NewPatternDialog {
            scale_length: Some(NEW_PATTERN_SCALE_LENGTH),
            drum: false,
            row: SCALE_LENGTH,
            button: OK_BUTTON,
            then,
        }
    }

    /// What the Scale length steps through: any scale, then each number of notes.
    fn lengths() -> Vec<Option<i64>> {
        std::iter::once(None)
            .chain((MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).map(Some))
            .collect()
    }

    /// Step the scale length, any scale below the fewest notes, stopping at either end.
    fn step(&mut self, step: Step) {
        let lengths = Self::lengths();
        let place = lengths
            .iter()
            .position(|length| *length == self.scale_length)
            .unwrap_or(0);
        self.scale_length = lengths[stepped_place(place, lengths.len(), step)];
    }

    /// Close and hand on the kind chosen.
    fn accept(&mut self, app: &mut App) {
        app.go_back();
        let length = if self.drum { None } else { self.scale_length };
        (self.then)(app, self.drum, length);
    }

    /// Each field's value as shown: a drum pattern's scale length is the blocked cell's mark.
    fn values(&self) -> [String; FIELDS] {
        let length = self
            .scale_length
            .map_or(marks::MSG_ANY_SCALE_LENGTH.to_string(), |length| {
                length.to_string()
            });
        let shown = if self.drum {
            marks::MSG_BLOCKED_CELL.to_string()
        } else {
            length
        };
        let toggle = if self.drum {
            marks::MSG_TOGGLE_ON
        } else {
            marks::MSG_FIELD_TOGGLE_OFF
        };
        [shown, toggle.to_string()]
    }

    /// The dialog's lines: each setting drawn as a settings page draws it, dim where it cannot be set, a blank line, then
    /// the buttons.
    fn lines(&self) -> Vec<Text> {
        let labels = [
            labels::MSG_SCALE_LENGTH_LABEL,
            labels::MSG_DRUM_PATTERN_LABEL,
        ];
        let width = labels
            .iter()
            .map(|label| cell_width(label))
            .max()
            .unwrap_or(0)
            + LABEL_ROOM;
        let mut lines = Vec::new();
        for (row, (label, value)) in labels.iter().zip(self.values()).enumerate() {
            let settable = if row == SCALE_LENGTH && self.drum {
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

/// The dialog's keys: ESC and Up and Down on every row; `[` and `]` and ENTER on the scale's length, `[` and `]` only for
/// a pattern of notes; Space on Drum; Left and Right and ENTER on the buttons.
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
            when: |dialog, _| dialog.row == SCALE_LENGTH && !dialog.drum,
            action: |dialog, _, _| dialog.step(Step::Back),
        },
        KeyEntry {
            binding: &Keys::MORE,
            when: |dialog, _| dialog.row == SCALE_LENGTH && !dialog.drum,
            action: |dialog, _, _| dialog.step(Step::Forward),
        },
        KeyEntry {
            binding: &Keys::OK,
            when: |dialog, _| dialog.row == SCALE_LENGTH,
            action: |dialog, app, _| dialog.accept(app),
        },
        KeyEntry {
            binding: &Keys::TOGGLE,
            when: |dialog, _| dialog.row == DRUM,
            action: |dialog, _, _| dialog.drum = !dialog.drum,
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
    /// Whether the cursor is on the row of buttons.
    fn on_buttons(&self, _app: &App) -> bool {
        self.row != SCALE_LENGTH && self.row != DRUM
    }

    /// The button beside the one chosen.
    /// Up or Down: the cursor to the row above or below, stopping at the first and the last.
    fn move_cursor(&mut self, key: &str) {
        self.row = stepped_place(self.row, ROWS, arrow_step(key));
    }

    fn choose_button(&mut self, key: &str) {
        let buttons = labels::MSG_NEW_PATTERN_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    /// ENTER on the buttons: OK makes the pattern, CANCEL closes the dialog.
    fn press_button(&mut self, app: &mut App) {
        if self.button == OK_BUTTON {
            self.accept(app);
        } else {
            app.go_back();
        }
    }
}

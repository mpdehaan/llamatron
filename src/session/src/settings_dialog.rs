// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog of an object's settings open over the page, such as Import MIDI, for every front end: the field or the
//! answer button its cursor is on, a text field's value typed in its box, each key on it as a settings page takes it,
//! and the set changed as the object says once answered.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::history::History;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::pages::page_tab::PageRow;

use crate::input::key::Key;
use crate::open_dialog::{AnswerButton, OpenDialog};
use crate::prompts::Reply;
use crate::set_session::SetSession;

/// The keys that step a field's value down and up, as on a settings page.
const STEP_DOWN: Key = Key::Character('[');
const STEP_UP: Key = Key::Character(']');
/// A step of a field's value down and up.
const DOWNWARD: i64 = -1;
const UPWARD: i64 = 1;

/// Where a settings dialog's cursor stands: on a field, by its setting, or on an answer button under the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogPlace {
    Field(SettingId),
    Button(AnswerButton),
}

/// A field of a settings dialog: the rows it is read and changed through, its setting and its row's facts.
#[derive(Clone)]
pub struct DialogField {
    pub rows: SharedRows,
    pub setting: SettingId,
    pub row: ResolvedRow,
}

/// What a key or a click on a settings dialog asks of the session: the dialog answered with a button, an edit of the
/// field under its cursor, or the text typed in that field's box stored.
#[derive(Clone, Debug, PartialEq)]
pub enum DialogPress {
    Answer(AnswerButton),
    Edit(FieldEdit<'static>),
    Type(String),
}

/// A dialog of an object's settings: the object with the steps of filling it in, where its cursor stands, and the text
/// being typed in a field's box.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingsDialog {
    pub(crate) steps: History<SharedPending>,
    place: DialogPlace,
    typed: Option<String>,
}

/// The fields of the first tab of an object, in its order, as they stand.
fn dialog_fields(object: &SharedPending, scope: ReadScope<'_>) -> Vec<DialogField> {
    let field = |row: PageRow| match row {
        PageRow::Setting { rows, setting } => {
            let row = rows.row(scope, setting)?;
            Some(DialogField { rows, setting, row })
        }
        PageRow::Voice { .. } | PageRow::Fixed { .. } => None,
    };
    let columns = object.page_tabs(scope).into_iter().take(1).flat_map(|tab| tab.columns);
    columns.flat_map(|column| column.rows).filter_map(field).collect()
}

impl SettingsDialog {
    /// The dialog of an object, its cursor on its first field.
    pub fn new(object: SharedPending, scope: ReadScope<'_>) -> SettingsDialog {
        let first = dialog_fields(&object, scope).first().map(|field| field.setting);
        let place = first.map_or(DialogPlace::Button(AnswerButton::Yes), DialogPlace::Field);
        SettingsDialog { steps: History::new(object), place, typed: None }
    }

    /// The object the dialog fills in.
    pub fn object(&self) -> &SharedPending {
        self.steps.current()
    }

    /// Its fields in order, as the object now stands.
    pub fn fields(&self, scope: ReadScope<'_>) -> Vec<DialogField> {
        dialog_fields(self.object(), scope)
    }

    /// Put the cursor on a field, as where an undo changed it.
    pub(crate) fn put_on_field(&mut self, setting: SettingId) {
        self.place = DialogPlace::Field(setting);
    }

    /// Where the cursor stands.
    pub fn place(&self) -> DialogPlace {
        self.place
    }

    /// The text being typed in the box of the field under the cursor, where its box is open.
    pub fn typed(&self) -> Option<&str> {
        self.typed.as_deref()
    }

    /// The field under the cursor, where it is on one.
    pub fn field(&self, scope: ReadScope<'_>) -> Option<DialogField> {
        let DialogPlace::Field(setting) = self.place else { return None };
        self.fields(scope).into_iter().find(|field| field.setting == setting)
    }

    /// A key, as a settings page takes it: while a box is open, ENTER stores its text; else Up and Down move over the
    /// fields, then the answer buttons under them, Left and Right between the buttons, `[` and `]` step the field's
    /// value, Space flips a switch, `Bksp` clears the field, ENTER opens a text field's box, flips a switch and answers
    /// with the button the cursor is on. What the key asks of the session is given back; none where it only moved the
    /// cursor or opened a box.
    pub fn press(&mut self, key: Key, scope: ReadScope<'_>) -> Option<DialogPress> {
        if self.typed.is_some() {
            return if key == Key::Enter { self.take_typed() } else { None };
        }
        let edit = match (self.place, key) {
            (DialogPlace::Button(button), Key::Enter) => return Some(DialogPress::Answer(button)),
            (DialogPlace::Button(_), Key::Left) => {
                self.place = DialogPlace::Button(AnswerButton::Yes);
                return None;
            }
            (DialogPlace::Button(_), Key::Right) => {
                self.place = DialogPlace::Button(AnswerButton::No);
                return None;
            }
            (_, Key::Up) => {
                self.move_cursor(DOWNWARD, scope);
                return None;
            }
            (_, Key::Down) => {
                self.move_cursor(UPWARD, scope);
                return None;
            }
            (DialogPlace::Field(_), Key::Enter) => return self.open_field(scope),
            (DialogPlace::Field(_), STEP_DOWN) => FieldEdit::Step(DOWNWARD),
            (DialogPlace::Field(_), STEP_UP) => FieldEdit::Step(UPWARD),
            (DialogPlace::Field(_), Key::Space) => FieldEdit::Flip,
            (DialogPlace::Field(_), Key::Backspace) => FieldEdit::Clear,
            _ => return None,
        };
        Some(DialogPress::Edit(edit))
    }

    /// The cursor moved a field up or down, from the last field onto the first answer button and back; it stops at
    /// either end.
    fn move_cursor(&mut self, by: i64, scope: ReadScope<'_>) {
        let fields: Vec<SettingId> =
            self.fields(scope).into_iter().map(|field| field.setting).collect();
        let at = match self.place {
            DialogPlace::Field(setting) => fields.iter().position(|each| *each == setting),
            DialogPlace::Button(_) => Some(fields.len()),
        };
        let moved = at.and_then(|at| at.checked_add_signed(isize::try_from(by).ok()?));
        self.place = match moved.map(|moved| (moved, fields.get(moved))) {
            Some((_, Some(setting))) => DialogPlace::Field(*setting),
            Some((moved, None)) if moved == fields.len() => DialogPlace::Button(AnswerButton::Yes),
            _ => self.place,
        };
    }

    /// ENTER on the field under the cursor: a switch flipped; a text field's box opened, holding its value.
    fn open_field(&mut self, scope: ReadScope<'_>) -> Option<DialogPress> {
        let row = self.field(scope)?.row;
        match row.control {
            ControlKind::Toggle => return Some(DialogPress::Edit(FieldEdit::Flip)),
            ControlKind::Typed if row.choices.is_none() => {
                self.typed = Some(row.own.choice_text().unwrap_or_default());
            }
            _ => {}
        }
        None
    }

    /// The text typed in the box open, to be stored in its field, the box closing; none for a blank text, which leaves
    /// the field as it was, as the text UI did.
    fn take_typed(&mut self) -> Option<DialogPress> {
        let typed = self.typed.take()?;
        let text = typed.trim();
        (!text.is_empty()).then(|| DialogPress::Type(text.to_string()))
    }

    /// A text typed or pasted into the open box, cut to the most characters its field takes; nothing where none is
    /// open.
    pub fn type_text(&mut self, text: &str, scope: ReadScope<'_>) {
        let longest = self.field(scope).and_then(|field| field.row.longest).unwrap_or(usize::MAX);
        if let Some(typed) = self.typed.as_mut() {
            *typed = text.chars().take(longest).collect();
        }
    }

    /// ESC on the dialog: the box open closed, its field as it was; false where none is open.
    pub fn close_layer(&mut self) -> bool {
        self.typed.take().is_some()
    }

    /// A click on a field, the cursor put there; a double click's second click opens it as ENTER does.
    pub fn click_field(
        &mut self,
        setting: SettingId,
        is_opening: bool,
        scope: ReadScope<'_>,
    ) -> Option<DialogPress> {
        if self.typed.is_some() {
            return None;
        }
        let was_there = self.place == DialogPlace::Field(setting);
        self.place = DialogPlace::Field(setting);
        if is_opening && was_there {
            return self.open_field(scope);
        }
        None
    }
}

impl SetSession {
    /// Open a dialog of an object's settings over the page.
    pub fn open_settings_dialog(&mut self, object: SharedPending) {
        let dialog = SettingsDialog::new(object, self.document.scope());
        self.open_dialog(OpenDialog::Settings(Box::new(dialog)));
    }

    /// What a key or a click on the settings dialog shown asks: its answer given; or its field under the cursor changed as
    /// a page's field is, a refusal shown and nothing changed.
    pub(crate) fn follow_dialog_press(&mut self, pressed: &DialogPress) -> Option<Reply> {
        let edit = match pressed {
            DialogPress::Answer(button) => return self.answer_with(*button),
            DialogPress::Edit(edit) => *edit,
            DialogPress::Type(text) => FieldEdit::Type(text),
        };
        let Some(OpenDialog::Settings(dialog)) = &self.dialog else { return None };
        let DialogField { rows, setting, .. } = dialog.field(self.document.scope())?;
        if let Err(refusal) = self.edit(|edited, _| rows.edit(edited, setting, edit)) {
            self.show_refusal(refusal);
        }
        None
    }
}

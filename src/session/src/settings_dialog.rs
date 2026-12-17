// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog of an object's settings open over the page, such as Import MIDI, for every front end: the field or the
//! answer button its cursor is on, a text field's value typed in its box, each key on it as a settings page takes it,
//! and the set changed as the object says once answered.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::commands::settings_dialog::DialogObject;
use llamatron_model::fields::field_edits::{FieldEdit, SettingEdit};
use llamatron_model::objects::setlist::Setlist;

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

/// A dialog of an object's settings: the object, where its cursor stands, and the text being typed in a field's box.
#[derive(Clone, Debug)]
pub struct SettingsDialog {
    object: Box<dyn DialogObject>,
    place: DialogPlace,
    typed: Option<String>,
}

impl PartialEq for SettingsDialog {
    /// Two dialogs are the same where they show the same: their title, settings, remarks, cursor and box.
    fn eq(&self, other: &SettingsDialog) -> bool {
        self.object.title() == other.object.title()
            && self.object.settings() == other.object.settings()
            && self.object.remarks() == other.object.remarks()
            && self.place == other.place
            && self.typed == other.typed
    }
}

impl SettingsDialog {
    /// The dialog of an object, its cursor on its first field.
    pub fn new(object: Box<dyn DialogObject>) -> SettingsDialog {
        let first = object.rows().first().map(|(setting, _)| *setting);
        let place = first.map_or(DialogPlace::Button(AnswerButton::Yes), DialogPlace::Field);
        SettingsDialog { object, place, typed: None }
    }

    pub fn object(&self) -> &dyn DialogObject {
        self.object.as_ref()
    }

    /// Where the cursor stands.
    pub fn place(&self) -> DialogPlace {
        self.place
    }

    /// The text being typed in the box of the field under the cursor, where its box is open.
    pub fn typed(&self) -> Option<&str> {
        self.typed.as_deref()
    }

    /// The row of the field under the cursor, where it is on a field.
    pub fn row(&self) -> Option<ResolvedRow> {
        let DialogPlace::Field(setting) = self.place else { return None };
        self.object.rows().into_iter().find(|(each, _)| *each == setting).map(|(_, row)| row)
    }

    /// A key, as a settings page takes it: while a box is open, ENTER stores its text; else Up and Down move over the
    /// fields, then the answer buttons under them, Left and Right between the buttons, `[` and `]` step the field's
    /// value, Space flips a switch, `Bksp` clears the field, ENTER opens a text field's box, flips a switch and answers
    /// with the button the cursor is on. An edit refused is given back, nothing changed.
    pub fn press(&mut self, key: Key, setlist: &Setlist) -> Result<Option<AnswerButton>, Refused> {
        if self.typed.is_some() {
            if key == Key::Enter {
                self.store_typed(setlist)?;
            }
            return Ok(None);
        }
        let edit = match (self.place, key) {
            (DialogPlace::Button(button), Key::Enter) => return Ok(Some(button)),
            (DialogPlace::Button(_), Key::Left) => {
                self.place = DialogPlace::Button(AnswerButton::Yes);
                return Ok(None);
            }
            (DialogPlace::Button(_), Key::Right) => {
                self.place = DialogPlace::Button(AnswerButton::No);
                return Ok(None);
            }
            (_, Key::Up) => {
                self.move_cursor(DOWNWARD);
                return Ok(None);
            }
            (_, Key::Down) => {
                self.move_cursor(UPWARD);
                return Ok(None);
            }
            (DialogPlace::Field(_), Key::Enter) => return self.open_field(setlist).map(|()| None),
            (DialogPlace::Field(_), STEP_DOWN) => FieldEdit::Step(DOWNWARD),
            (DialogPlace::Field(_), STEP_UP) => FieldEdit::Step(UPWARD),
            (DialogPlace::Field(_), Key::Space) => FieldEdit::Flip,
            (DialogPlace::Field(_), Key::Backspace) => FieldEdit::Clear,
            _ => return Ok(None),
        };
        self.edit(edit, setlist).map(|()| None)
    }

    /// The cursor moved a field up or down, from the last field onto the first answer button and back; it stops at
    /// either end.
    fn move_cursor(&mut self, by: i64) {
        let fields: Vec<SettingId> = self.object.rows().into_iter().map(|(each, _)| each).collect();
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

    /// An edit of the field under the cursor.
    fn edit(&mut self, edit: FieldEdit<'_>, setlist: &Setlist) -> Result<(), Refused> {
        let DialogPlace::Field(setting) = self.place else { return Ok(()) };
        self.object.edit(SettingEdit { setting, edit }, setlist)
    }

    /// ENTER on the field under the cursor: a switch flipped; a text field's box opened, holding its value.
    fn open_field(&mut self, setlist: &Setlist) -> Result<(), Refused> {
        let Some(row) = self.row() else { return Ok(()) };
        match row.control {
            ControlKind::Toggle => self.edit(FieldEdit::Flip, setlist),
            ControlKind::Typed if row.choices.is_none() => {
                self.typed = Some(row.own.choice_text().unwrap_or_default());
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// The text typed stored in the field whose box is open, the box closing; a blank text stores nothing, as the text
    /// UI kept the name it had.
    fn store_typed(&mut self, setlist: &Setlist) -> Result<(), Refused> {
        let typed = self.typed.take().unwrap_or_default();
        let text = typed.trim();
        if text.is_empty() {
            return Ok(());
        }
        self.edit(FieldEdit::Type(text), setlist)
    }

    /// A text typed or pasted into the open box, cut to the most characters its field takes; nothing where none is
    /// open.
    pub fn type_text(&mut self, text: &str) {
        let longest = self.row().and_then(|row| row.longest).unwrap_or(usize::MAX);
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
        setlist: &Setlist,
    ) -> Result<(), Refused> {
        if self.typed.is_some() {
            return Ok(());
        }
        let was_there = self.place == DialogPlace::Field(setting);
        self.place = DialogPlace::Field(setting);
        if is_opening && was_there {
            return self.open_field(setlist);
        }
        Ok(())
    }
}

impl SetSession {
    /// Open a dialog of an object's settings over the page.
    pub fn open_settings_dialog(&mut self, object: Box<dyn DialogObject>) {
        self.open_dialog(OpenDialog::Settings(Box::new(SettingsDialog::new(object))));
    }

    /// A settings dialog answered with its first button: the set changed as its object says, as one undo step, and the
    /// result applied as an operation's is; a refusal shown, nothing changed.
    pub(crate) fn answer_settings_dialog(&mut self, dialog: &SettingsDialog) -> Option<Reply> {
        let was_live = self.live_pages();
        let result = self.edit(|edited, _| dialog.object().answer(edited));
        self.apply_result(result, &was_live).map(|outcome| Reply::Applied(Box::new(outcome)))
    }
}

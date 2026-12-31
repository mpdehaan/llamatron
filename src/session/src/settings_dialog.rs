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
use llamatron_model::commands::dialog::field_prompt;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::page_tab::PageRow;
use llamatron_model::pages::tab_builder::WantedTabs;

use crate::input::key::Key;
use crate::open_dialog::{AnswerButton, DialogSpot, OpenDialog};
use crate::prompts::{Dropdown, Reply};
use crate::set_session::SetSession;

/// The keys that step a field's value down and up, as on a settings page.
const STEP_DOWN: Key = Key::Character('[');
const STEP_UP: Key = Key::Character(']');
/// A step of a field's value down and up.
const DOWNWARD: i64 = -1;
const UPWARD: i64 = 1;

/// Where a settings dialog's cursor is: on a field, by its setting, or on an answer button under the fields.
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

impl DialogField {
    /// Whether the field is changed by choosing from a list, as every field with choices that can be changed is but a
    /// switch.
    fn has_list(&self) -> bool {
        self.row.can_be_changed()
            && self.row.control != ControlKind::Toggle
            && self.row.choices.is_some()
    }
}

/// What a key or a click on a settings dialog asks of the session: the dialog answered with a button, an edit of the
/// field under its cursor, the list of that field's choices opened, or the text typed in that field's box stored.
#[derive(Clone, Debug, PartialEq)]
pub enum DialogPress {
    Answer(AnswerButton),
    Edit(FieldEdit<'static>),
    OpenChoices,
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

/// The fields of the first tab of an object, in its order, as they are now.
fn dialog_fields(object: &SharedPending, scope: ReadScope<'_>) -> Vec<DialogField> {
    let field = |row: PageRow| {
        let PageRow::Setting { rows, setting } = row else { return None };
        let row = rows.row(scope, setting)?;
        Some(DialogField { rows, setting, row })
    };
    let tabs = object.tabs(WantedTabs::First, scope);
    let rows = tabs.into_iter().flat_map(|tab| tab.columns).flat_map(|column| column.rows);
    rows.filter_map(field).collect()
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

    /// Its fields in order, as the object is now.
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
    /// value, Space flips a switch, `Bksp` clears the field, ENTER opens a text field's box or the list of a field of
    /// choices, flips a switch and answers with the button the cursor is on. What the key asks of the session is given
    /// back; none where it only moved the cursor or opened a box.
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
        let fields = self.fields(scope);
        let places: Vec<DialogPlace> =
            fields.iter().map(|field| DialogPlace::Field(field.setting)).collect();
        // An answer button is after the last field.
        let at = places.iter().position(|each| *each == self.place).unwrap_or(places.len());
        let moved = isize::try_from(by).ok().and_then(|by| at.checked_add_signed(by));
        self.place = match moved.map(|moved| (moved, places.get(moved))) {
            Some((_, Some(place))) => *place,
            Some((moved, None)) if moved == places.len() => DialogPlace::Button(AnswerButton::Yes),
            _ => self.place,
        };
    }

    /// ENTER on the field under the cursor: a switch flipped; the list of a field of choices asked for; a text's or a
    /// number's box opened with its value in it; nothing on a field that cannot be changed.
    fn open_field(&mut self, scope: ReadScope<'_>) -> Option<DialogPress> {
        let field = self.field(scope).filter(|field| field.row.can_be_changed())?;
        if field.has_list() {
            return Some(DialogPress::OpenChoices);
        }
        match field.row.control {
            ControlKind::Toggle => return Some(DialogPress::Edit(FieldEdit::Flip)),
            ControlKind::Typed | ControlKind::Stepped | ControlKind::Gauge(_) => {
                self.typed = Some(field_prompt(&field.row).1);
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

    /// A text typed or pasted into the open box, as its field takes it; nothing where none is open.
    pub fn type_text(&mut self, text: &str, scope: ReadScope<'_>) {
        let limit = self.field(scope).map(|field| field.row.text_limit);
        if let (Some(typed), Some(limit)) = (self.typed.as_mut(), limit) {
            *typed = limit.fit(text);
        }
    }

    /// ESC on the dialog: the box open closed, its field as it was; false where none is open.
    pub fn close_layer(&mut self) -> bool {
        self.typed.take().is_some()
    }

    /// A click on a place of the dialog: on a field as `click_field` says; nothing elsewhere.
    pub(crate) fn click(&mut self, spot: DialogSpot, scope: ReadScope<'_>) -> Option<DialogPress> {
        match spot {
            DialogSpot::Field(setting) => self.click_field(setting, scope),
            DialogSpot::OpenField(setting) => self.double_click_field(setting, scope),
            _ => None,
        }
    }

    /// A click on a field, the cursor put there and the list of a field of choices asked for, as on a settings page;
    /// nothing while a box is open.
    fn click_field(&mut self, setting: SettingId, scope: ReadScope<'_>) -> Option<DialogPress> {
        if self.typed.is_some() {
            return None;
        }
        self.place = DialogPlace::Field(setting);
        self.field(scope)?.has_list().then_some(DialogPress::OpenChoices)
    }

    /// The second click of a double click on a field: the field the cursor is on opened as ENTER opens it, and any other
    /// clicked.
    fn double_click_field(
        &mut self,
        setting: SettingId,
        scope: ReadScope<'_>,
    ) -> Option<DialogPress> {
        if self.typed.is_some() || self.place != DialogPlace::Field(setting) {
            return self.click_field(setting, scope);
        }
        self.open_field(scope)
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
        match pressed {
            DialogPress::Answer(button) => return self.answer_with(*button),
            DialogPress::Edit(edit) => self.edit_dialog_field(*edit),
            DialogPress::OpenChoices => self.open_dialog_choices(),
            DialogPress::Type(text) => self.edit_dialog_field(FieldEdit::Type(text)),
        }
        None
    }

    /// The settings dialog shown and the field under its cursor; none where neither is.
    fn dialog_under_keys(&self) -> Option<(&SettingsDialog, DialogField)> {
        let Some(OpenDialog::Settings(dialog)) = &self.dialog else { return None };
        dialog.field(self.document.scope()).map(|field| (dialog.as_ref(), field))
    }

    /// An edit of the field under the settings dialog's cursor, a refusal shown and nothing changed.
    fn edit_dialog_field(&mut self, edit: FieldEdit<'_>) {
        let Some((_, DialogField { rows, setting, .. })) = self.dialog_under_keys() else { return };
        if let Err(refusal) = self.edit(|edited, _| rows.edit(edited, setting, edit)) {
            self.show_refusal(refusal);
        }
    }

    /// The choices of the field under the settings dialog's cursor asked in a dropdown under the field, as a page's
    /// field's are, the dialog shown again once a choice is made or refused.
    fn open_dialog_choices(&mut self) {
        let Some((dialog, field)) = self.dialog_under_keys() else { return };
        let dropdown = Dropdown::DialogField(Box::new(dialog.clone()));
        self.ask_in_dropdown(dropdown, Some(field.rows), &FieldPicker::of(&field.row));
    }

    /// The settings dialog that asked a choice shown again, the choice of a row of its list made in its field.
    pub(crate) fn choose_in_dialog(&mut self, dialog: Box<SettingsDialog>, row: usize) {
        self.dialog = Some(OpenDialog::Settings(dialog));
        let field = self.dialog_under_keys().map(|(_, field)| field);
        let key = field.and_then(|field| FieldPicker::of(&field.row).keys.get(row).cloned());
        if let Some(key) = key {
            self.edit_dialog_field(FieldEdit::Choose(key.as_deref()));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use llamatron_document::testing::fixtures::wizard_song;
    use llamatron_exporters::constants::export_kinds::ExportKind;
    use llamatron_importers::import_choices::{
        CHORDS, CONTROLS, LONGEST_PATTERN, SONG_NAME, UNIQUE_NAMES,
    };
    use llamatron_model::fields::field_edits::FieldEdit;
    use llamatron_model::objects::pattern::STEP_SIZE;
    use llamatron_playback::export_progress::ExportProgress;

    use super::{DialogPlace, DialogPress, SettingsDialog};
    use crate::open_dialog::OpenDialog;
    use crate::set_session::SetSession;

    /// Where the test saves the MIDI file it imports, in the top folder's scratch folder, which git ignores.
    const WORKING_FOLDER: &str = "../../scratch/tests/settings_dialog";

    /// A session with the Import MIDI dialog open on its own song, exported as a MIDI file.
    fn importing_session() -> SetSession {
        let mut session = SetSession::new(wizard_song());
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER);
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let kind = ExportKind::GeneralMidi;
        let target = kind.target_in(&session.document, &folder);
        let file = kind.write(&session.document, &target, &ExportProgress::default());
        let file = file.expect("the song exports").display().to_string();
        assert!(session.take_dropped(file).is_none(), "a MIDI file asks for its import");
        session
    }

    fn settings_dialog(session: &SetSession) -> SettingsDialog {
        match session.dialog() {
            Some(OpenDialog::Settings(dialog)) => dialog.as_ref().clone(),
            _ => unreachable!("the Import MIDI dialog is open"),
        }
    }

    /// One click puts the cursor on a field, and asks for the list of a field of choices; the second click of two flips a
    /// switch and opens the box of a text field.
    #[test]
    fn one_click_lists_a_fields_choices_and_two_open_any_other_field() {
        let session = importing_session();
        let scope = session.document.scope();
        let flips = || Some(DialogPress::Edit(FieldEdit::Flip));
        let lists = || Some(DialogPress::OpenChoices);
        let fields = [
            (SONG_NAME.id(), None, None),
            (LONGEST_PATTERN.id(), lists(), lists()),
            (STEP_SIZE.id(), lists(), lists()),
            (UNIQUE_NAMES.id(), None, flips()),
            (CHORDS.id(), None, flips()),
            (CONTROLS.id(), None, flips()),
        ];
        assert_eq!(settings_dialog(&session).fields(scope).len(), fields.len());
        for (setting, one, two) in fields {
            let mut dialog = settings_dialog(&session);
            assert_eq!(dialog.click_field(setting, scope), one, "one click on {setting:?}");
            assert_eq!(dialog.place(), DialogPlace::Field(setting));
            assert_eq!(dialog.typed(), None, "one click opens no box");
            assert_eq!(dialog.double_click_field(setting, scope), two, "two clicks on {setting:?}");
            assert_eq!(dialog.typed().is_some(), setting == SONG_NAME.id(), "{setting:?}'s box");
        }
    }
}

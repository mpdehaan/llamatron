// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog of an object's settings, the session's (`SettingsDialog`), drawn on the glass as every such dialog is: its
//! remarks above its fields, its fields in one column as a settings page's, the cursor on the one it is on, its remarks
//! below them, the box a text field is typed in while open, and its two answer buttons; and the field a click lands on.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_session::settings_dialog::{DialogField, DialogPlace, SettingsDialog};

use crate::description::details::{
    UiColumnFrame, UiColumnGroupDescription, UiDetailsDescription, UiFieldDescription,
};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle, UiTextBox};
use crate::looks::details::{column_of, field_of};
use crate::looks::remarks::remarks_grid;
use crate::subwindows::confirmation::titled_answer_buttons;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The target of a field at a place among the dialog's fields.
fn field_target(at: usize) -> UiTargetId {
    UiTargetId(UiTargetRange::DialogFields.first() + u32::try_from(at).unwrap_or_default())
}

/// The target of the field under the dialog's cursor; none where the cursor is on an answer button.
pub fn cursor_target(dialog: &SettingsDialog, document: &Document) -> Option<UiTargetId> {
    let DialogPlace::Field(setting) = dialog.place() else { return None };
    let fields = dialog.fields(document.scope());
    fields.iter().position(|field| field.setting == setting).map(field_target)
}

fn described_field(row: &ResolvedRow, target: UiTargetId) -> UiFieldDescription {
    field_of(row, row.label.to_string(), target)
}

/// The field under the dialog's cursor, by its row and as it is described; none on an answer button, nor while its box
/// is open.
pub fn field_under_cursor(
    dialog: &SettingsDialog,
    document: &Document,
) -> Option<(ResolvedRow, UiFieldDescription)> {
    let field = dialog.field(document.scope()).filter(|_| dialog.typed().is_none())?;
    let described = described_field(&field.row, cursor_target(dialog, document)?);
    Some((field.row, described))
}

/// The dialog's look: its remarks above, its fields in one column, the cursor on the field it stands on while no box is
/// open, and its remarks below, each remarks a drawing.
fn settings_look(dialog: &SettingsDialog, document: &Document) -> UiDetailsDescription {
    let object = dialog.object();
    let remarks = object.remarks();
    let described = |(at, DialogField { row, .. }): (usize, &DialogField)| {
        described_field(row, field_target(at))
    };
    let fields = dialog.fields(document.scope()).iter().enumerate().map(described).collect();
    let cursor = cursor_target(dialog, document).filter(|_| dialog.typed().is_none());
    UiDetailsDescription {
        opening: Some(remarks_grid(&remarks.above)),
        groups: vec![UiColumnGroupDescription::new(vec![column_of(
            None,
            fields,
            UiColumnFrame::Unboxed,
        )])],
        grid: Some(remarks_grid(&remarks.below)),
        cursor,
        ..UiDetailsDescription::default()
    }
}

/// A settings dialog: its title over its look, the box of the field being typed while open, and its answer buttons
/// under its own titles, the keys' cursor on the one it stands on.
pub fn settings_subwindow(dialog: &SettingsDialog, document: &Document) -> UiSubwindowDescription {
    let object = dialog.object();
    let look = UiPageDescription::Details(Box::new(settings_look(dialog, document)));
    let buttons = titled_answer_buttons(object.answer_titles());
    let subwindow =
        UiSubwindowDescription::dialog(object.title(), UiSubwindowStyle::Plain, look, buttons);
    match (dialog.typed().zip(dialog.field(document.scope())), dialog.place()) {
        (Some((text, field)), _) => {
            let text_box = UiTextBox {
                target: UiTargetId(UiTargetRange::TextBox.first()),
                text: text.to_string(),
                area: None,
                longest: field.row.text_limit.longest(),
                is_on_last_line: false,
            };
            subwindow.asking(Command::Yes, Some(text_box))
        }
        (None, DialogPlace::Button(button)) => subwindow.asking(button.command(), None),
        (None, DialogPlace::Field(_)) => subwindow,
    }
}

/// The field of a settings dialog under a press, its second click of a double click opening it; none off its fields.
pub fn settings_dialog_spot(
    dialog: &SettingsDialog,
    document: &Document,
    press: &UiPointerPress,
) -> Option<DialogSpot> {
    let at = UiTargetRange::DialogFields.place_of(press.target)?;
    let setting = dialog.fields(document.scope()).get(at)?.setting;
    Some(match press.clicks {
        UiClickCount::Single => DialogSpot::Field(setting),
        UiClickCount::Double => DialogSpot::OpenField(setting),
    })
}

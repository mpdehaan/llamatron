// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog of an object's settings, the session's (`SettingsDialog`), drawn on the glass as every such dialog is: its
//! remarks above its fields, its fields in one column as a settings page's, each group under its heading and a button
//! beside a field where it has one, the cursor on the one it is on, its remarks below them, the box a text field is typed
//! in while open, and its answer buttons; and what a click lands on.

use llamatron_document::Document;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::page::PageGroup;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_session::settings_dialog::{
    DialogGroup, DialogItem, DialogLine, DialogPlace, SettingsDialog,
};

use crate::description::details::{
    UiColumnFrame, UiColumnGroupDescription, UiDetailsDescription, UiFieldDescription,
};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle, UiTextBox};
use crate::looks::details::{button_field, column_of, field_of, second_beside};
use crate::looks::remarks::remarks_grid;
use crate::subwindows::confirmation::titled_answer_buttons;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The target of a field at a place among the dialog's fields.
fn field_target(at: usize) -> UiTargetId {
    UiTargetId(UiTargetRange::DialogFields.first() + u32::try_from(at).unwrap_or_default())
}

/// The target of what the dialog's cursor is on among its lines; none where the cursor is on an answer button.
pub fn cursor_target(dialog: &SettingsDialog, document: &Document) -> Option<UiTargetId> {
    let items = dialog.items(document.scope());
    items.iter().position(|item| item.place() == dialog.place()).map(field_target)
}

/// The dialog's lines as one column shows them, the first of each group under the group's heading, each thing's target
/// its place among what is on the lines.
fn described_lines(groups: Vec<DialogGroup>) -> Vec<UiFieldDescription> {
    let mut targets = (0..).map(field_target);
    let mut described = |rows: &SharedRows, item: &DialogItem| {
        let target = targets.next()?;
        Some(match item {
            DialogItem::Field(field) => field_of(&field.row, field.row.label.to_string(), target),
            DialogItem::Button { button, is_locked } => {
                button_field(rows, button.command(), Availability::enabled_if(!is_locked), target)
            }
        })
    };
    let mut fields = Vec::new();
    for DialogGroup { mut heading, lines } in groups {
        for DialogLine { field, second } in lines {
            let first = described(&field.rows, &DialogItem::Field(field.clone()));
            let Some(first) = first else { continue };
            let second =
                second.map(|second| second_beside(&field.row, described(&field.rows, &second)));
            fields.push(UiFieldDescription { heading_above: heading.take(), second, ..first });
        }
    }
    fields
}

/// The dialog's look: its remarks above, its fields in one column, the cursor on the field it stands on while no box is
/// open, and its remarks below, each remarks a drawing.
fn settings_look(dialog: &SettingsDialog, document: &Document) -> UiDetailsDescription {
    let object = dialog.object();
    let remarks = object.remarks();
    let fields = described_lines(dialog.groups(document.scope()));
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
        ..UiDetailsDescription::new(PageGroup::Set)
    }
}

/// A settings dialog: its title over its look, the box of the field being typed while open, and its answer buttons
/// under its own titles, the keys' cursor on the one it stands on.
pub fn settings_subwindow(dialog: &SettingsDialog, document: &Document) -> UiSubwindowDescription {
    let object = dialog.object();
    let look = UiPageDescription::Details(Box::new(settings_look(dialog, document)));
    let title = object.caption(document.scope()).name;
    let buttons = titled_answer_buttons(dialog.answer_bar(), object.answer_titles());
    let subwindow = UiSubwindowDescription::dialog(&title, UiSubwindowStyle::Plain, look, buttons);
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
        (None, DialogPlace::Button(button)) if cursor_target(dialog, document).is_none() => {
            subwindow.asking(button.command(), None)
        }
        (None, _) => subwindow,
    }
}

/// The field of a settings dialog under a press, its second click of a double click opening it, or the button beside
/// one, where it can be pressed; none off them.
pub fn settings_dialog_spot(
    dialog: &SettingsDialog,
    document: &Document,
    press: &UiPointerPress,
) -> Option<DialogSpot> {
    let at = UiTargetRange::DialogFields.place_of(press.target)?;
    Some(match (dialog.items(document.scope()).get(at)?, press.clicks) {
        (DialogItem::Field(field), UiClickCount::Single) => DialogSpot::Field(field.setting),
        (DialogItem::Field(field), UiClickCount::Double) => DialogSpot::OpenField(field.setting),
        (DialogItem::Button { is_locked: true, .. }, _) => DialogSpot::Drawing,
        (DialogItem::Button { button, .. }, _) => DialogSpot::FieldButton(*button),
    })
}

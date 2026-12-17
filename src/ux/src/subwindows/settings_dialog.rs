// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog of an object's settings, the session's (`SettingsDialog`), drawn on the glass as every such dialog is: its
//! remarks above its fields, its fields in one column as a settings page's, the cursor on the one it stands on, its
//! remarks below them, the box a text field is typed in while open, and its two answer buttons; and the field a click
//! lands on.

use llamatron_document::Document;
use llamatron_drawing::text::Text;
use llamatron_drawing::theme::{style_of, TextRole};
use llamatron_drawing::{wrapped, Styles};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::settings_dialog::{Remark, RemarkWeight};
use llamatron_model::pages::page::PageGroup;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_session::settings_dialog::{DialogPlace, SettingsDialog};

use crate::description::details::{UiColumnGroupDescription, UiDetailsDescription, UiPageStripe};
use crate::description::grid::UiCharacterGrid;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle, UiTextBox};
use crate::looks::bespoke::character_grid;
use crate::looks::details::{column_of, field_of};
use crate::subwindows::confirmation::{answer_command, titled_answer_buttons};
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The cells a remark's lines are broken at.
const REMARK_WIDTH: usize = 64;

/// The target of a field at a place among the dialog's fields.
fn field_target(at: usize) -> UiTargetId {
    UiTargetId(UiTargetRange::DialogFields.first() + u32::try_from(at).unwrap_or_default())
}

/// Some remarks drawn, each broken into lines at the remarks' width, a detail dim.
fn remarks_grid(remarks: &[Remark]) -> UiCharacterGrid {
    let lines: Vec<Text> = remarks
        .iter()
        .flat_map(|remark| {
            let style = match remark.weight {
                RemarkWeight::Main => Styles::PLAIN,
                RemarkWeight::Detail => style_of(TextRole::Remark),
            };
            wrapped(&remark.text, REMARK_WIDTH)
                .into_iter()
                .map(move |line| Text::styled(&line.text(), style))
        })
        .collect();
    character_grid(&lines)
}

/// The dialog's look: its remarks above, its fields in one column, the cursor on the field it stands on while no box is
/// open, and its remarks below, each remarks a drawing.
fn settings_look(dialog: &SettingsDialog, document: &Document) -> UiDetailsDescription {
    let object = dialog.object();
    let remarks = object.remarks();
    let rows = object.rows();
    let fields = rows
        .iter()
        .enumerate()
        .map(|(at, (_, row))| field_of(row, row.label.to_string(), document, field_target(at)))
        .collect();
    let cursor = match dialog.place() {
        DialogPlace::Field(setting) if dialog.typed().is_none() => {
            rows.iter().position(|(each, _)| *each == setting).map(field_target)
        }
        _ => None,
    };
    let stripe = UiPageStripe { color: PageGroup::Set, caption: String::new() };
    UiDetailsDescription {
        opening: Some(remarks_grid(&remarks.above)),
        groups: vec![UiColumnGroupDescription::new(vec![column_of(None, fields)])],
        grid: Some(remarks_grid(&remarks.below)),
        cursor,
        ..UiDetailsDescription::new(stripe)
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
    match (dialog.typed(), dialog.place()) {
        (Some(text), _) => {
            let text_box = UiTextBox {
                target: UiTargetId(UiTargetRange::TextBox.first()),
                text: text.to_string(),
                area: None,
                longest: dialog.row().and_then(|row| u32::try_from(row.longest?).ok()),
                is_on_last_line: false,
            };
            subwindow.asking(Command::Yes, Some(text_box))
        }
        (None, DialogPlace::Button(button)) => subwindow.asking(answer_command(button), None),
        (None, DialogPlace::Field(_)) => subwindow,
    }
}

/// The field of a settings dialog under a press, its second click of a double click opening it; none off its fields.
pub fn settings_dialog_spot(dialog: &SettingsDialog, press: &UiPointerPress) -> Option<DialogSpot> {
    let at = press.target.0.checked_sub(UiTargetRange::DialogFields.first())?;
    let (setting, _) = dialog.object().rows().get(usize::try_from(at).ok()?).cloned()?;
    Some(match press.clicks {
        UiClickCount::Single => DialogSpot::Field(setting),
        UiClickCount::Double => DialogSpot::OpenField(setting),
    })
}

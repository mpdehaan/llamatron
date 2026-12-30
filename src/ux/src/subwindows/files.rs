// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog that asks for a file or a folder described on the glass: the folder it shows with its files, the box its
//! name is typed in, and its buttons; and the row of it under the pointer.

use llamatron_core::editing::icon::Icon;
use llamatron_document::folder::{Folder, FolderEntry, FolderRow};
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::AnswerTitles;
use llamatron_model::file::file_job::{FileJob, ListedFiles};
use llamatron_session::file_dialog::{FileDialog, FilePlace};
use llamatron_session::open_dialog::DialogSpot;
use llamatron_strings::text::labels::MSG_NAME_LABEL;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::text::{files, fill};
use llamatron_strings::{file_text, named};

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{
    UiFilesPart, UiShownFolder, UiSubwindowDescription, UiSubwindowStyle, UiTextBox,
};
use crate::subwindows::confirmation::title_answers;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The dialog that asks for a file: its icon and its title; the folder's path over its rows, the one marked under the
/// cursor; what the folder contains that no row shows; the box of the name; and its buttons, the main one lit while the
/// keys are in the box, where ENTER presses it.
pub fn folder_subwindow(dialog: &FileDialog) -> UiSubwindowDescription {
    let (job, folder) = (dialog.job(), dialog.folder());
    let part = UiFilesPart {
        icon: job.command.icon(),
        folder: Some(UiShownFolder {
            path: folder.path().display().to_string(),
            empty: job.none_in_folder().filter(|_| !folder.has_files()).map(str::to_string),
            foot: foot(job, folder),
            name_label: MSG_NAME_LABEL.to_string(),
            has_name_keys: dialog.place() == FilePlace::Name,
        }),
        line: None,
        question: None,
    };
    let look = UiPageDescription::List(folder_rows(folder, dialog.marked()));
    let subwindow =
        UiSubwindowDescription::dialog(job.title, UiSubwindowStyle::Folder, look, buttons(dialog))
            .with_files(part);
    let name_box = Some(UiTextBox {
        target: UiTargetId(UiTargetRange::TextBox.first()),
        text: dialog.name().to_string(),
        area: None,
        longest: dialog.longest_name(),
        is_on_last_line: false,
    });
    match dialog.place() {
        FilePlace::Button(button) => subwindow.asking(button.command(), name_box),
        FilePlace::Name => subwindow.with_text_box(name_box),
    }
}

/// The dialog's buttons under its own titles, the main one lit while the keys are in the box.
fn buttons(dialog: &FileDialog) -> Vec<UiBarButton> {
    let mut buttons = enabled_buttons(dialog.job().buttons());
    let titles = AnswerTitles { accept: dialog.accept_title(), refuse: ActionTitle::CANCEL };
    title_answers(&mut buttons, titles);
    if dialog.place() == FilePlace::Name {
        for button in buttons.iter_mut().filter(|button| button.action == Command::Yes) {
            button.availability = Availability::Active;
        }
    }
    buttons
}

/// The line at the foot of a job's list: how many files of the folder it does not show, or that it shows none.
fn foot(job: &FileJob, folder: &Folder) -> String {
    match job.listed {
        ListedFiles::OfKind(kind) => {
            file_text::files_not_shown(folder.files_not_shown(), kind.name, kind.extensions)
        }
        ListedFiles::None => files::MSG_NO_FILES_SHOWN.to_string(),
    }
}

/// A folder's rows as a list, each with its icon, the row marked under the cursor.
fn folder_rows(folder: &Folder, marked: Option<usize>) -> UiListDescription {
    let cells = folder.rows().iter().map(row_cells).collect();
    let mut list = UiListDescription::of_rows(cells, UiTargetRange::FolderRows.first());
    for (row, shown) in list.rows.iter_mut().zip(folder.rows()) {
        row.icon = Some(match shown {
            FolderRow::Above => Icon::ArrowUp,
            FolderRow::Folder(_) => Icon::Folder,
            FolderRow::File(_) => Icon::Music,
        });
    }
    list.cursor = marked.and_then(|row| list.row_target(row));
    list
}

/// A row's name, the date and time it was changed, and a file's size.
fn row_cells(row: &FolderRow) -> Vec<String> {
    match row {
        FolderRow::Above => vec![files::MSG_FOLDER_ABOVE.to_string(), String::new(), String::new()],
        FolderRow::Folder(entry) => {
            let name = named(files::MSG_FOLDER_SHOWN, &[(fill::NAME, entry.name.as_str().into())]);
            vec![name, changed(entry), String::new()]
        }
        FolderRow::File(entry) => {
            vec![entry.name.clone(), changed(entry), file_text::size(entry.bytes)]
        }
    }
}

/// The date and time an entry was changed; empty where the system does not say.
fn changed(entry: &FolderEntry) -> String {
    entry.changed.map(file_text::changed_at).unwrap_or_default()
}

/// The place of the dialog under a press: the box of the name, or a row, which the second click of a double click
/// opens; none off them.
pub fn folder_spot(press: &UiPointerPress) -> Option<DialogSpot> {
    if UiTargetRange::TextBox.place_of(press.target).is_some() {
        return Some(DialogSpot::FileName);
    }
    let row = UiTargetRange::FolderRows.place_of(press.target)?;
    Some(match press.clicks {
        UiClickCount::Single => DialogSpot::FolderRow(row),
        UiClickCount::Double => DialogSpot::OpenFolderRow(row),
    })
}

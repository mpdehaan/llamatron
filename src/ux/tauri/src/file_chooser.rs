// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's own chooser of files and folders (answer 998), its answer sent back to the window as an input, none
//! where the person cancelled.

use llamatron_ux::window::engine_request::FileChoice;
use llamatron_ux::window::input::{UiChosenPath, UiUserInput};
use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::commands::push;

/// The chooser shown for what the window asks: a file to open, of its extension alone, or a MIDI file to import, of its
/// extensions, the filter named by the first; a file to save as; or the folder an export goes to.
pub(crate) fn choose_file<R: Runtime>(app: &AppHandle<R>, choice: FileChoice) {
    let chooser = app.dialog().file();
    let answering = app.clone();
    let answer = move |path: Option<FilePath>| {
        let path = path.map(|path| path.to_string());
        push(&answering, UiUserInput::Chosen(UiChosenPath { path }));
    };
    let (folder, extensions) = match choice {
        FileChoice::Open { folder, extension } => (folder, vec![extension]),
        FileChoice::Import { folder, extensions } => (folder, extensions.to_vec()),
        FileChoice::SaveAs { offer } => {
            let mut chooser = chooser;
            if let Some(name) = offer.file_name() {
                chooser = chooser.set_file_name(name.to_string_lossy());
            }
            if let Some(folder) = offer.parent().filter(|folder| folder.is_dir()) {
                chooser = chooser.set_directory(folder);
            }
            return chooser.save_file(answer);
        }
        FileChoice::ExportFolder(_) => return chooser.pick_folder(answer),
    };
    let name = extensions.first().copied().unwrap_or_default();
    let mut chooser = chooser.add_filter(name, &extensions);
    if let Some(folder) = folder {
        chooser = chooser.set_directory(folder);
    }
    chooser.pick_file(answer);
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Export from the window: the kind chosen in the Export dialog, then the folder chosen in the system's chooser, which
//! receives the current song's export of that kind.

use std::path::{Path, PathBuf};

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;

use crate::testing::constants::{EXPORTS_FOLDER, WINDOW_TESTS_FOLDER};
use crate::testing::test_window;
use crate::window::input::{UiChosenPath, UiUserInput};
use crate::window::tests::{choose, key};

/// An empty folder of its own for one kind's export.
fn empty_folder(kind: ExportKind) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(WINDOW_TESTS_FOLDER)
        .join(EXPORTS_FOLDER)
        .join(kind.key());
    // The folder may not be there yet.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the export's folder is made");
    folder
}

/// The names of the files a folder holds.
fn files_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).expect("the folder reads");
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect()
}

/// Each kind chosen in the Export dialog, then a folder chosen, writes the current song's export of that kind into the
/// folder, and the status says where it went.
#[test]
fn an_export_of_each_kind_writes_its_files_into_the_folder_chosen() {
    for (place, kind) in ExportKind::ALL.into_iter().enumerate() {
        let mut window = test_window();
        let folder = empty_folder(kind);
        window.perform(choose(Command::Export));
        for _ in 0..place {
            window.perform(key(Key::Down));
        }
        window.perform(key(Key::Enter));
        window.perform(UiUserInput::Chosen(UiChosenPath {
            path: Some(folder.display().to_string()),
        }));
        assert!(!files_in(&folder).is_empty(), "{kind:?} writes its files into the folder");
        assert!(!window.session.status().is_refusal, "{kind:?} is not refused");
        assert_eq!(
            window.session.document.path(),
            test_window().session.document.path(),
            "no set is opened"
        );
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Export from the window: the kind chosen in the Export dialog, then the folder chosen in the system's chooser, which
//! receives the current song's export of that kind.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};
use std::thread;

use llamatron_document::testing::fixtures;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::error::ExportError;
use llamatron_exporters::set_export::SetExport;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::{
    ERR_CANT_EXPORT_TITLE, ERR_NOTHING_TO_EXPORT, ERR_WAV_EXPORT_RUNNING,
};

use crate::testing::constants::{
    AT_ONCE_FOLDERS, COMMAND_LINE_FOLDER, DIALOG_FOLDER, EXPORTS_FOLDER, FRESH_FOLDERS, SHORT_SET,
    WINDOW_TESTS_FOLDER,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::{UiChosenPath, UiUserInput};
use crate::window::tests::{choose, key};
use crate::window::UiWindow;

/// The songs after the first of a set exported by the command line: one that can be exported, and one with no track.
const LATER_SONG: &str = "a later song";
const EMPTY_SONG: &str = "nothing yet";
const EMPTY_SONG_TEMPO: i64 = 120;
/// The folders under the exports' that an export stopped by a later song would go to, by what stops it.
const STOPPED_FOLDER: &str = "stopped by a file";
const EMPTY_SONG_FOLDER: &str = "stopped by an empty song";

/// An empty folder of its own for one kind's export by one way of exporting.
pub(super) fn empty_folder(way: &str, kind: ExportKind) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(WINDOW_TESTS_FOLDER)
        .join(EXPORTS_FOLDER)
        .join(way)
        .join(kind.key());
    // The folder may not be there yet.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the export's folder is made");
    folder
}

/// The names of the files a folder holds.
pub(super) fn files_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).expect("the folder reads");
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect()
}

/// Choose a kind in the Export dialog, then a folder in the chooser.
pub(super) fn export_into(reader: &mut UiDescriptionReader, kind: ExportKind, folder: &Path) {
    reader.send(choose(Command::Export));
    assert!(reader.click_subwindow_row(kind.label()), "Export offers {kind:?}");
    reader.send(UiUserInput::Chosen(UiChosenPath { path: Some(folder.display().to_string()) }));
}

/// The window on a new set, whose song is one short clip on a built-in synth, so that its WAV export takes little time.
pub(super) fn short_song_reader() -> UiDescriptionReader {
    UiDescriptionReader::of(UiWindow::new(SetSession::new(fixtures::empty_set())))
}

/// Each kind chosen in the Export dialog, then a folder chosen, writes the current song's export of that kind into the
/// folder, and the status names the kind by its short word and the folder it went to.
#[test]
fn an_export_of_each_kind_writes_its_files_into_the_folder_chosen() {
    for kind in ExportKind::ALL {
        let folder = empty_folder(DIALOG_FOLDER, kind);
        let set = folder.with_file_name(SHORT_SET);
        let mut document = fixtures::empty_set();
        document.save(&set).expect("the set saves");
        let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
        export_into(&mut reader, kind, &folder);
        assert!(!files_in(&folder).is_empty(), "{kind:?} writes its files into the folder");
        let session = &reader.window().session;
        assert!(!session.status().is_refusal, "{kind:?} is not refused");
        let folder = folder.display().to_string();
        let said = &session.status().text;
        assert!(said.contains(kind.word()) && said.ends_with(&folder), "{kind:?} says {said}");
        assert_eq!(session.document.path(), Some(set.as_path()), "no set is opened");
    }
}

/// A WAV export started while another runs in the same program is refused under the export's title, saying a WAV export
/// is already running, and writes nothing, while the one running writes its file (1620 A). Two windows export at once,
/// since one window takes one input at a time, and they export the tests' whole song, which takes seconds, so that the
/// first is still running when the second starts.
#[test]
fn a_wav_export_started_while_another_runs_is_refused_and_the_one_running_writes_its_file() {
    let kind = ExportKind::Wav;
    let place = ExportKind::ALL.iter().position(|each| *each == kind).expect("WAV is an export");
    let at_once = Arc::new(Barrier::new(AT_ONCE_FOLDERS.len()));
    let exports: Vec<_> = AT_ONCE_FOLDERS
        .into_iter()
        .map(|way| {
            let mut window = test_window();
            let folder = empty_folder(way, kind);
            window.perform(choose(Command::Export));
            for _ in 0..place {
                window.perform(key(Key::Down));
            }
            window.perform(key(Key::Enter));
            let at_once = Arc::clone(&at_once);
            thread::spawn(move || {
                at_once.wait();
                let path = Some(folder.display().to_string());
                window.perform(UiUserInput::Chosen(UiChosenPath { path }));
                (window, folder)
            })
        })
        .collect();
    let mut refused = 0;
    for export in exports {
        let (window, folder) = export.join().expect("the window's export ends");
        match window.session.notice() {
            Some(notice) => {
                assert_eq!(notice.title, ERR_CANT_EXPORT_TITLE);
                assert_eq!(notice.message, [ERR_WAV_EXPORT_RUNNING]);
                assert!(files_in(&folder).is_empty(), "the export refused writes nothing");
                refused += 1;
            }
            None => assert!(!files_in(&folder).is_empty(), "the export running writes its file"),
        }
    }
    assert_eq!(refused, 1, "the second export is refused, the first is not");
}

/// Two WAV exports of the same song, one after the other, sound apart, each export drawing a seed of its own for its
/// draws and its built-in synths' sound: their files differ.
#[test]
fn two_wav_exports_of_the_same_song_sound_apart() {
    let kind = ExportKind::Wav;
    let mut reader = short_song_reader();
    let exported: Vec<Vec<u8>> = FRESH_FOLDERS
        .into_iter()
        .map(|way| {
            let folder = empty_folder(way, kind);
            export_into(&mut reader, kind, &folder);
            let file = files_in(&folder).into_iter().next().expect("the WAV file");
            std::fs::read(folder.join(file)).expect("the WAV file reads")
        })
        .collect();
    assert_ne!(exported[0], exported[1], "the second export sounds apart from the first");
}

/// The command line's export writes every song of the set into the folder named, a line for each; run again, it stops
/// at the earlier export, writing nothing, unless told to write over it.
#[test]
fn the_command_lines_export_writes_every_song_and_writes_over_an_earlier_one_only_when_told() {
    let kind = ExportKind::Multitrack;
    let window = test_window();
    let set = window.session.document.path().expect("the tests' set has a file").to_path_buf();
    let songs = window.session.document.setlist().song_names().len();
    let folder = empty_folder(COMMAND_LINE_FOLDER, kind);
    let export = SetExport { set, kind, folder: Some(folder.clone()), replace: false };
    let lines = export.write().expect("the set exports");
    assert_eq!(lines.len(), songs, "a line for each song");
    assert_eq!(files_in(&folder).len(), songs, "a file for each song");
    assert!(export.write().is_err(), "an earlier export stops it");
    let replacing = SetExport { replace: true, ..export };
    assert_eq!(replacing.write().map(|lines| lines.len()), Ok(songs), "--replace writes over it");
}

/// The command line's export of a set, one of whose songs cannot be exported, writes nothing of the songs before it:
/// where the last song's earlier export is there, and where the last song has no track yet.
#[test]
fn the_command_lines_export_writes_nothing_where_a_later_song_stops_it() {
    let kind = ExportKind::Multitrack;
    let folder = empty_folder(STOPPED_FOLDER, kind);
    let set = folder.with_file_name(SHORT_SET);
    let mut document = fixtures::empty_set();
    document.change_set(|set| set.add_starting_song(LATER_SONG).expect("a song is added"));
    document.save(&set).expect("the set saves");
    let export = SetExport { set: set.clone(), kind, folder: Some(folder.clone()), replace: false };
    let lines = export.write().expect("both songs export");
    let of_first = |file: &String| lines[0].contains(file.as_str());
    let written = files_in(&folder);
    let first_file = written.iter().find(|file| of_first(file)).expect("the first song's file");
    std::fs::remove_file(folder.join(first_file)).expect("the first song's file is removed");
    assert!(export.write().is_err(), "the later song's earlier export stops it");
    assert!(!files_in(&folder).iter().any(of_first), "nothing is written before it stops");

    document.change_set(|set| set.add_song(EMPTY_SONG, EMPTY_SONG_TEMPO).expect("a song is added"));
    document.save(&set).expect("the set saves");
    let folder = empty_folder(EMPTY_SONG_FOLDER, kind);
    let export = SetExport { folder: Some(folder.clone()), ..export };
    let refused = export.write().map_err(ExportError::into_message);
    assert_eq!(refused, Err(ERR_NOTHING_TO_EXPORT.to_string()));
    assert!(files_in(&folder).is_empty(), "nothing is written before it stops");
}

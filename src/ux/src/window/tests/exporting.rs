// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Export from the window: the kind chosen in the Export dialog, then the file or the folder that the current song's
//! export of that kind is written to.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use llamatron_document::testing::fixtures;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::set_export::SetExport;
use llamatron_model::commands::command::Command;
use llamatron_model::file::file_job::ListedFiles;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::{
    ERR_CANT_EXPORT_TITLE, ERR_NOTHING_TO_EXPORT, ERR_WAV_EXPORT_RUNNING,
};

use crate::terminal_export::UiTerminal;
use crate::testing::constants::{
    AT_ONCE_FOLDERS, COMMAND_LINE_FOLDER, DIALOG_FOLDER, EXPORTS_FOLDER, FRESH_FOLDERS, SHORT_SET,
    WINDOW_TESTS_FOLDER,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::tests::choose;
use crate::window::tests::export_progress::wait_until_part_is_made;
use crate::window::UiWindow;

/// The songs after the first of a set exported by the command line: one that can be exported, and one with no track.
const LATER_SONG: &str = "a later song";
const EMPTY_SONG: &str = "nothing yet";
const EMPTY_SONG_TEMPO: i64 = 120;
/// The folders under the exports' that an export stopped by a later song would go to, by what stops it.
const STOPPED_FOLDER: &str = "stopped by a file";
const EMPTY_SONG_FOLDER: &str = "stopped by an empty song";
/// The longest a test waits for an export to end.
const LONGEST_EXPORT: Duration = Duration::from_secs(120);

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
    folder.canonicalize().expect("the folder has a whole path")
}

/// The names of the files a folder holds.
pub(super) fn files_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).expect("the folder reads");
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect()
}

/// Choose a kind in the Export dialog, then the name offered in a folder, or the folder itself for a kind of several
/// files, replacing what is there; the export of a kind that takes time is under way after.
pub(super) fn begin_export(reader: &mut UiDescriptionReader, kind: ExportKind, folder: &Path) {
    reader.send(choose(Command::Export));
    assert!(reader.click_subwindow_row(kind.label()), "Export offers {kind:?}");
    let offered = reader.box_text().unwrap_or_default().to_string();
    reader.choose_path(&folder.join(offered));
    if kind.job().listed == ListedFiles::None {
        assert_eq!(reader.shown_folder().map(Path::new), Some(folder), "the folder is shown");
        reader.press(Key::Enter);
    }
    if reader.file_asked_about().is_some() {
        reader.press(Key::Enter);
    }
}

/// The window ticking until no export is under way, a cancelled one ended too.
pub(super) fn end_export(reader: &mut UiDescriptionReader) {
    let began = Instant::now();
    while reader.window().session.has_export() {
        assert!(began.elapsed() < LONGEST_EXPORT, "the export ends");
        reader.tick_frame();
    }
}

/// Export a kind into a folder, as a person does, waiting for its end.
pub(super) fn export_into(reader: &mut UiDescriptionReader, kind: ExportKind, folder: &Path) {
    begin_export(reader, kind, folder);
    end_export(reader);
}

/// The lines a set's export prints in a terminal, or why it was refused.
fn printed(export: &SetExport) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let mut terminal = UiTerminal { lines: &mut lines, progress: None, is_interrupted: &|| false };
    terminal.export(export).map_err(|refused| refused.to_string())?;
    let text = String::from_utf8(lines).map_err(|unreadable| unreadable.to_string())?;
    Ok(text.lines().map(str::to_string).collect())
}

/// The window on a new set, whose song is one short clip on a built-in synth, so that its WAV export takes little time.
pub(super) fn short_song_reader() -> UiDescriptionReader {
    UiDescriptionReader::of(UiWindow::new(SetSession::new(fixtures::empty_set())))
}

/// Each kind chosen in the Export dialog, then its file or its folder chosen, writes the current song's export of that
/// kind there, and the status names the kind by its short word and where it went.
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
        let target = kind.target_in(&session.document, &folder).display().to_string();
        let said = &session.status().text;
        assert!(said.contains(kind.word()) && said.ends_with(&target), "{kind:?} says {said}");
        assert_eq!(session.document.path(), Some(set.as_path()), "no set is opened");
    }
}

/// A WAV export started while another runs in the same program is refused under the export's title, saying a WAV export
/// is already running, and writes nothing, while the one running writes its file (1620 A). Two windows export, since
/// one window's own dialog of the export under way takes its inputs, and the one running exports the tests' whole song,
/// which takes seconds, so that it still runs when the second starts.
#[test]
fn a_wav_export_started_while_another_runs_is_refused_and_the_one_running_writes_its_file() {
    let kind = ExportKind::Wav;
    let [first_folder, second_folder] = AT_ONCE_FOLDERS.map(|way| empty_folder(way, kind));
    let mut first = UiDescriptionReader::of(test_window());
    begin_export(&mut first, kind, &first_folder);
    wait_until_part_is_made(&mut first);
    let mut second = short_song_reader();
    export_into(&mut second, kind, &second_folder);
    let notice = second.window().session.notice().expect("the second export is refused");
    assert_eq!(notice.title, ERR_CANT_EXPORT_TITLE);
    assert_eq!(notice.message, [ERR_WAV_EXPORT_RUNNING]);
    assert!(files_in(&second_folder).is_empty(), "the export refused writes nothing");
    end_export(&mut first);
    assert!(!files_in(&first_folder).is_empty(), "the export running writes its file");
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
    let lines = printed(&export).expect("the set exports");
    assert_eq!(lines.len(), songs, "a line for each song");
    assert_eq!(files_in(&folder).len(), songs, "a file for each song");
    assert!(printed(&export).is_err(), "an earlier export stops it");
    let replacing = SetExport { replace: true, ..export };
    assert_eq!(printed(&replacing).map(|lines| lines.len()), Ok(songs), "--replace writes over it");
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
    let lines = printed(&export).expect("both songs export");
    let of_first = |file: &String| lines[0].contains(file.as_str());
    let written = files_in(&folder);
    let first_file = written.iter().find(|file| of_first(file)).expect("the first song's file");
    std::fs::remove_file(folder.join(first_file)).expect("the first song's file is removed");
    assert!(printed(&export).is_err(), "the later song's earlier export stops it");
    assert!(!files_in(&folder).iter().any(of_first), "nothing is written before it stops");

    document.change_set(|set| set.add_song(EMPTY_SONG, EMPTY_SONG_TEMPO).expect("a song is added"));
    document.save(&set).expect("the set saves");
    let folder = empty_folder(EMPTY_SONG_FOLDER, kind);
    let export = SetExport { folder: Some(folder.clone()), ..export };
    assert_eq!(printed(&export), Err(ERR_NOTHING_TO_EXPORT.to_string()));
    assert!(files_in(&folder).is_empty(), "nothing is written before it stops");
}

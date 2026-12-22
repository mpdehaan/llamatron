// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song, a track and a scene named with marks a path or a file gives a meaning are exported in every format: each
//! file's name has an underscore for each mark a file's name cannot hold, and each file reads back.

use std::io::Read;
use std::path::{Path, PathBuf};

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::xml::{parse, Element};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::errors::ERR_MIDI_NO_NOTES;
use llamatron_strings::importing::MSG_IMPORT_TITLE;
use llamatron_strings::labels::MSG_NAME_LABEL;

use super::damaged_midi::import;
use super::exporting::{empty_folder, export_into, files_in, short_song_reader};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The folder these exports go to; the names a person types for a song, and how a file's name writes each; and the name
/// of its track, which a Live set writes, and its scene.
mod test_names {
    pub(super) const TYPED_FOLDER: &str = "typed_exports";
    const SLASHED: &str = "verse a/b";
    const SLASHED_IN_FILE: &str = "verse_a_b";
    const QUOTED: &str = "}; {name} \"x\" <script>";
    const QUOTED_IN_FILE: &str = "};_{name}_\"x\"_<script>";
    const STARRED: &str = "..\\a: # * 'b'";
    const STARRED_IN_FILE: &str = ".._a:_#___'b'";
    pub(super) const SONG_NAMES: [(&str, &str); 3] =
        [(SLASHED, SLASHED_IN_FILE), (QUOTED, QUOTED_IN_FILE), (STARRED, STARRED_IN_FILE)];
    pub(super) const TRACK_NAME: &str = "<script>&\"a/b\" {track}";
}
use test_names::{SONG_NAMES, TRACK_NAME, TYPED_FOLDER};

/// The key that renames what Arrange's cursor is on.
const RENAME_KEY: Key = Key::Character('n');
/// The attribute of a Live set's name, and how a WAV file starts, then the bytes its header says follow.
const LIVE_NAME: &str = "Value";
const WAV_START: &[u8] = b"RIFF";
const WAV_SIZE_END: usize = 8;

/// A name typed into the box a rename opens.
fn type_name(reader: &mut UiDescriptionReader, name: &str) {
    assert!(reader.type_in_box(name), "the box of a name is open");
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "{name} is taken");
}

/// The short song under a name, its one track and its one scene named with marks too.
fn named_song_reader(song: &str) -> UiDescriptionReader {
    let mut reader = short_song_reader();
    let track = reader.track_names().into_iter().next().and_then(|name| reader.track_header(&name));
    let scene = reader.scene_names().into_iter().next().and_then(|name| reader.scene_header(&name));
    for header in [track, scene] {
        let header = header.expect("Arrange shows the song's track and scene");
        assert!(reader.click_place(&header, UiClickCount::Single));
        reader.press(RENAME_KEY);
        type_name(&mut reader, TRACK_NAME);
    }
    assert!(reader.click_place(&Focus::Corner, UiClickCount::Single), "Arrange shows its gear");
    assert!(reader.move_to(MSG_NAME_LABEL));
    reader.press(Key::Enter);
    type_name(&mut reader, song);
    reader
}

/// A Live set unzipped and read: one of its names is the track's, as typed.
fn assert_live_set_reads(file: &Path) {
    let zipped = std::fs::File::open(file).expect("the Live set opens");
    let mut text = String::new();
    flate2::read::GzDecoder::new(zipped).read_to_string(&mut text).expect("the Live set unzips");
    let root: Element =
        parse(&text).unwrap_or_else(|error| panic!("the Live set reads: {error:?}"));
    let mut elements = Vec::new();
    root.each(&mut elements);
    let mut names = elements.iter().filter_map(|element| element.get(LIVE_NAME));
    assert!(names.any(|name| name == TRACK_NAME), "the track's name is in the Live set");
}

/// Import MIDI reads a MIDI file: its dialog opens, or says the file plays no notes, as the stem of a track without
/// clips does.
fn assert_midi_reads(file: &Path) {
    let reader = import(file);
    let is_silent = reader.subwindow_rows().iter().any(|line| line.contains(ERR_MIDI_NO_NOTES));
    let is_open = reader.subwindow_title() == Some(MSG_IMPORT_TITLE);
    assert!(is_open || is_silent, "{}: {:?}", file.display(), reader.subwindow_rows());
}

/// A WAV file's header says how many bytes follow it.
fn assert_wav_reads(file: &Path) {
    let bytes = std::fs::read(file).expect("the WAV file reads");
    assert!(bytes.starts_with(WAV_START));
    let size = bytes[WAV_START.len()..WAV_SIZE_END].try_into().expect("four bytes");
    let size = usize::try_from(u32::from_le_bytes(size)).expect("a file's size");
    assert_eq!(size, bytes.len() - WAV_SIZE_END);
}

/// A file an export of a kind wrote reads back.
fn assert_reads(kind: ExportKind, file: &Path) {
    match kind {
        ExportKind::LiveSet => assert_live_set_reads(file),
        ExportKind::Wav => assert_wav_reads(file),
        ExportKind::Stems
        | ExportKind::Multitrack
        | ExportKind::Clips
        | ExportKind::GeneralMidi => assert_midi_reads(file),
    }
}

/// The files an export of a kind writes into an empty folder.
fn exported_files(reader: &mut UiDescriptionReader, kind: ExportKind) -> Vec<PathBuf> {
    let folder = empty_folder(TYPED_FOLDER, kind);
    export_into(reader, kind, &folder);
    let status = reader.status();
    assert!(status.is_some_and(|status| !status.is_refusal), "{kind:?}: {status:?}");
    files_in(&folder).into_iter().map(|name| folder.join(name)).collect()
}

/// Each kind of export of a song so named writes its files into the folder chosen, each with the song's name made safe
/// in its own, and each file reads back.
#[test]
fn a_song_named_with_marks_is_exported_in_every_format_and_reads_back() {
    for (song, in_file) in SONG_NAMES {
        let mut reader = named_song_reader(song);
        for kind in ExportKind::ALL {
            let files = exported_files(&mut reader, kind);
            assert!(!files.is_empty(), "{kind:?} writes its files");
            let is_named = |file: &PathBuf| file.display().to_string().contains(in_file);
            assert!(files.iter().all(is_named), "{files:?}");
            for file in &files {
                assert_reads(kind, file);
            }
        }
    }
}

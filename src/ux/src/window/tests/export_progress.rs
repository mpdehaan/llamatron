// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A WAV export under way in the window: its progress in a dialog while the window answers, and its cancel, which leaves
//! no file and silences stuck notes.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use llamatron_document::testing::test_names::NOWHERE;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_math::Rational;
use llamatron_model::commands::command::Command;
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;

use super::exporting::{begin_export, empty_folder, end_export, files_in, short_song_reader};
use super::silent_tracks::set_playing_through;
use crate::description::details::UiFieldControl;
use crate::testing::constants::{
    AGAIN_FOLDER, BUTTON_FOLDER, ESC_FOLDER, LEFT_GOING_FOLDER, QUITTING_FOLDER, WATCHED_FOLDER,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{UiRegionClick, UiUserInput};
use crate::window::tests::{choose, key};
use crate::window::UiWindow;

/// The dialog's title and what its line starts with, as the design draws them.
const TITLE: &str = "Export WAV";
const LINE_START: &str = "Exporting";
/// What the status says of a cancelled export.
const CANCELLED: &str = "export cancelled";
/// An earlier export's bytes, which a cancelled export leaves as they are.
const EARLIER: &[u8] = b"an earlier export";
/// The fewest percentages shown between an export's start and its end, for a person to see it go on.
const FEWEST_SHOWN: usize = 5;
/// The longest an answer to an input or a tick may take while an export runs, far under the export's own time.
const LONGEST_ANSWER: Duration = Duration::from_secs(2);
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// The label of a dialog's gauge of progress, the one field with none.
const UNLABELED: &str = "";

/// The percentage the dialog open shows beside its gauge, and how many of the gauge's segments are lit; none where no
/// progress is shown.
pub(super) fn shown_progress(reader: &UiDescriptionReader) -> Option<(u32, u32)> {
    if !reader.is_shown(UNLABELED) {
        return None;
    }
    let gauge = reader.dialog_field(UNLABELED);
    let UiFieldControl::Gauge { lit_to, .. } = gauge.control else { return None };
    let percent = Rational::parse_whole(gauge.value_text.strip_suffix('%')?).ok()?;
    Some((percent, lit_to))
}

/// The window ticking until an export shows that a part of its sound is made.
pub(super) fn wait_until_part_is_made(reader: &mut UiDescriptionReader) {
    let began = Instant::now();
    while shown_progress(reader).is_none_or(|(percent, _)| percent == 0) {
        assert!(began.elapsed() < LONGEST_WAIT, "the export goes on: {:?}", reader.status());
        reader.tick_frame();
    }
}

/// The window on the tests' set, one track of which plays through an external MIDI device, its WAV export part made
/// over an earlier one in the same place; and that place.
fn exporting_over_an_earlier_one(way: &str) -> (UiDescriptionReader, PathBuf) {
    connect_test_ports(&[NOWHERE]);
    let kind = ExportKind::Wav;
    let folder = empty_folder(way, kind);
    let window = UiWindow::new(SetSession::new(set_playing_through(NOWHERE)));
    let song = window.session.document.current_song_name().to_string();
    let file = folder.join(format!("{song}.wav"));
    std::fs::write(&file, EARLIER).expect("the earlier export is written");
    let mut reader = UiDescriptionReader::of(window);
    begin_export(&mut reader, kind, &folder);
    wait_until_part_is_made(&mut reader);
    (reader, file)
}

/// Nothing but a file is in its folder, and it is as it was before the export.
fn assert_only_the_earlier_one_is_left(file: &Path) {
    let folder = file.parent().expect("the export's folder");
    assert_eq!(files_in(folder).len(), 1, "no part is left: {:?}", files_in(folder));
    assert_eq!(std::fs::read(file).expect("the earlier export reads"), EARLIER);
}

/// A WAV export shows how much of the song is made, rising to its end, in a dialog titled Export WAV with Cancel, while
/// the window answers each input and tick at once; then the dialog closes, the file is there and the status says so.
#[test]
fn a_wav_export_shows_its_progress_while_the_window_answers_and_then_says_it_is_written() {
    let kind = ExportKind::Wav;
    let folder = empty_folder(WATCHED_FOLDER, kind);
    let mut reader = UiDescriptionReader::of(test_window());
    begin_export(&mut reader, kind, &folder);
    assert_eq!(reader.subwindow_title(), Some(TITLE));
    assert_eq!(reader.subwindow_actions(), [Command::Cancel]);
    let mut shown = Vec::new();
    let began = Instant::now();
    while reader.subwindow_title() == Some(TITLE) {
        assert!(began.elapsed() < LONGEST_WAIT, "the export ends: {shown:?}");
        assert!(reader.dialog_lines()[0].starts_with(LINE_START), "{:?}", reader.dialog_lines());
        shown.extend(shown_progress(&reader));
        let asked = Instant::now();
        reader.press(Key::Down);
        reader.tick_frame();
        assert!(asked.elapsed() < LONGEST_ANSWER, "the window answers in {:?}", asked.elapsed());
    }
    assert!(shown.is_sorted(), "the progress only rises: {shown:?}");
    shown.dedup();
    assert!(shown.len() >= FEWEST_SHOWN, "a person sees it go on: {shown:?}");
    assert!(shown.first() < shown.last(), "{shown:?}");
    assert!(!reader.is_subwindow_open(), "the dialog closes");
    assert_eq!(files_in(&folder).len(), 1, "the file is written, and no part is left");
    let said = &reader.window().session.status().text;
    assert!(said.contains(kind.word()), "the status says {said}");
}

/// Cancel and ESC each cancel a WAV export: the dialog closes at once, no file is written and no part of one is left, an
/// earlier file of its name stays as it was, and what Ctrl+T does is done, so that a device's stuck notes end.
#[test]
fn cancel_and_esc_each_leave_no_file_and_silence_stuck_notes() {
    let cancels = [(BUTTON_FOLDER, choose(Command::Cancel)), (ESC_FOLDER, key(Key::Escape))];
    for (way, cancel) in cancels {
        let (mut reader, file) = exporting_over_an_earlier_one(way);
        let is_silenced = |reader: &UiDescriptionReader| {
            reader.window().session.playback.transport().is_open_on(NOWHERE)
        };
        assert!(!is_silenced(&reader), "{way}: the device is not reached before");
        let asked = Instant::now();
        reader.send(cancel);
        assert!(asked.elapsed() < LONGEST_ANSWER, "{way}: answered in {:?}", asked.elapsed());
        assert!(!reader.is_subwindow_open(), "{way}: the dialog closes");
        assert_eq!(reader.status().map(|status| status.text.as_str()), Some(CANCELLED));
        assert!(is_silenced(&reader), "{way}: the device is silenced");
        end_export(&mut reader);
        assert_only_the_earlier_one_is_left(&file);
        assert!(!reader.is_subwindow_open(), "{way}: nothing more is told");
    }
}

/// A click beside the progress dialog, ENTER and F1 leave the export going.
#[test]
fn only_cancel_and_esc_end_an_export_under_way() {
    let kind = ExportKind::Wav;
    let folder = empty_folder(LEFT_GOING_FOLDER, kind);
    let mut reader = UiDescriptionReader::of(test_window());
    begin_export(&mut reader, kind, &folder);
    let beside = UiUserInput::Region(UiRegionClick { region: KeyRegion::Page });
    for input in [beside, key(Key::Enter), key(Key::F1)] {
        reader.send(input);
        assert_eq!(reader.subwindow_title(), Some(TITLE));
    }
    end_export(&mut reader);
    assert_eq!(files_in(&folder).len(), 1, "the file is written");
}

/// Closing the window while an export runs cancels it before the program quits, no part of its file left.
#[test]
fn closing_the_window_during_an_export_leaves_no_part_of_its_file() {
    let kind = ExportKind::Wav;
    let folder = empty_folder(QUITTING_FOLDER, kind);
    let mut reader = UiDescriptionReader::of(test_window());
    begin_export(&mut reader, kind, &folder);
    wait_until_part_is_made(&mut reader);
    let asked = reader.send(UiUserInput::Closing);
    assert_eq!(asked, [UiEngineRequest::Quit]);
    assert!(files_in(&folder).is_empty(), "{:?} is left", files_in(&folder));
}

/// An export started right after one was cancelled waits for that one to end and writes its file.
#[test]
fn an_export_started_after_a_cancelled_one_writes_its_file() {
    let kind = ExportKind::Wav;
    let folder = empty_folder(AGAIN_FOLDER, kind);
    let mut reader = short_song_reader();
    begin_export(&mut reader, kind, &folder);
    reader.press(Key::Escape);
    begin_export(&mut reader, kind, &folder);
    assert_eq!(reader.subwindow_title(), Some(TITLE));
    end_export(&mut reader);
    assert_eq!(files_in(&folder).len(), 1, "the file is written");
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person deletes on Arrange: a clip, a scene with no clips and a track with no clips go at once by Bksp, one
//! undo bringing each back (3689 A); a track that a clip grabs from asks first, though it has no clips.

use llamatron_core::editing::kind::ValueKind as _;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::ClipRef;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::clip::GRAB_TRACK;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::ADD_TRACK;
use llamatron_model::objects::track::Track;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::messages::MSG_DELETE_TRACK_TITLE;

use crate::testing::constants::{INSERT_STEP_KEY, TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The set as the window holds it.
fn set(reader: &UiDescriptionReader) -> Setlist {
    reader.window().session.document.setlist().clone()
}

/// Bksp pressed on what the cursor is on: nothing asked, the set changed, and one undo putting it back.
fn delete_at_once(reader: &mut UiDescriptionReader, what: &str) {
    let before = set(reader);
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), None, "{what}: nothing asked");
    assert_ne!(set(reader), before, "{what}: deleted at once");
    reader.press(UNDO_KEY);
    assert_eq!(set(reader), before, "{what}: one undo brings it back");
}

/// The window on Arrange, I pressed on a header clicked, which adds a scene after a scene or a track after a track,
/// with no clips, the cursor on it.
fn with_one_added(header: impl Fn(&UiDescriptionReader) -> Option<Focus>) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let place = header(&reader).expect("Arrange shows the header");
    assert!(reader.click_place(&place, UiClickCount::Single));
    reader.press(INSERT_STEP_KEY);
    assert_ne!(reader.cursor(), Some(place), "the cursor is on the one added");
    reader
}

#[test]
fn bksp_on_a_clip_deletes_it_at_once() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single));
    delete_at_once(&mut reader, "a clip");
}

#[test]
fn bksp_on_a_scene_with_no_clips_deletes_it_at_once() {
    let mut reader = with_one_added(|reader| reader.scene_header(TEST_SCENE));
    delete_at_once(&mut reader, "a scene with no clips");
}

#[test]
fn bksp_on_a_track_with_no_clips_deletes_it_at_once() {
    let mut reader = with_one_added(|reader| reader.track_header(TEST_TRACK));
    delete_at_once(&mut reader, "a track with no clips");
}

/// The window on Arrange, a clip of the tests' set grabbing from a track with no clips, the cursor on that track.
fn on_grabbed_track_without_clips() -> UiDescriptionReader {
    let mut window = test_window();
    let target = Target::NewTrack { after: None, is_drums: false };
    window.run_operation(&ADD_TRACK, Request::new(target));
    let song = window.session.document.song();
    let has_no_clips = |track: &&Track| song.track_clip_count(track.id()) == 0;
    let grabbed = song.tracks().iter().find(has_no_clips).map(Track::id).expect("the added track");
    let name = song.track_name(grabbed);
    let grabbing = song.tracks().iter().find(|track| track.name() == TEST_TRACK);
    let clip =
        ClipRef { scene: 0, track: grabbing.map(Track::id).expect("the tests' set's track") };
    let from = GRAB_TRACK.kind().to_plain(&grabbed).into_data();
    let grabs = window.session.edit(|scope, _| clip.write(scope, GRAB_TRACK.id(), from));
    grabs.expect("the clip grabs from the track");
    let mut reader = UiDescriptionReader::of(window);
    let header = reader.track_header(&name).expect("Arrange shows the track");
    assert!(reader.click_place(&header, UiClickCount::Single));
    reader
}

/// A track with no clips that a clip of another track grabs from asks first, saying that the clip stops grabbing; ESC
/// deletes nothing.
#[test]
fn bksp_on_a_track_with_no_clips_that_a_clip_grabs_from_asks_first() {
    let mut reader = on_grabbed_track_without_clips();
    let before = set(&reader);
    reader.press(Key::Backspace);
    assert!(reader.subwindow_title().is_some(), "asked first");
    let rows = reader.subwindow_rows();
    let [question, _clip_that_stops_grabbing] = rows.as_slice() else { panic!("{rows:?}") };
    assert!(question.starts_with(MSG_DELETE_TRACK_TITLE), "{question}");
    reader.press(Key::Escape);
    assert_eq!(set(&reader), before, "ESC deletes nothing");
}

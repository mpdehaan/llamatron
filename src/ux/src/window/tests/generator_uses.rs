// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a person deletes a generator in the sidebar's Generators: one that something uses is asked about first, the
//! question counting the scenes, tracks and clips that use it, and YES takes it out of each of them (3690 A).

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::{ClipRef, SceneRef, TrackRef};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::{clip, scene, track};
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;

use crate::testing::constants::{TEST_SET, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// The generator these tests delete.
const GENERATOR: &str = "spare generator";
/// How many scenes, tracks and clips of the tests' set use it.
const SCENES: usize = 1;
const TRACKS: usize = 2;
const CLIPS: usize = 3;

/// The set as the window holds it.
fn setlist(reader: &UiDescriptionReader) -> &Setlist {
    reader.window().session.document.setlist()
}

/// The section of the set that holds the generator: the first kind of generators there is.
fn section() -> &'static str {
    GENERATOR_REGISTRY[0].section
}

/// The generator added to the set, and used by one scene, two tracks and three clips.
fn add_used_generator(scope: &mut EditScope<'_>) -> Result<(), Refused> {
    scope.setlist.add_generator(&GENERATOR_REGISTRY[0], GENERATOR)?;
    let Some(song) = scope.song() else { return Ok(()) };
    let tracks: Vec<TrackRef> =
        song.tracks().iter().map(Track::id).take(TRACKS).map(|id| TrackRef { id }).collect();
    let clips: Vec<ClipRef> = (song.scenes().iter().enumerate())
        .flat_map(|(at, held)| {
            held.clip_slots().iter().map(move |(track, _)| ClipRef { scene: at, track: *track })
        })
        .take(CLIPS)
        .collect();
    let using = || Some(Data::List(vec![Data::Text(GENERATOR.to_string())]));
    SceneRef { index: 0 }.write(scope, scene::GENERATORS.id(), using())?;
    for held in tracks {
        held.write(scope, track::GENERATORS.id(), using())?;
    }
    for held in clips {
        held.write(scope, clip::GENERATORS.id(), using())?;
    }
    Ok(())
}

/// The window on the tests' set, the sidebar's cursor on the generator that things use.
fn on_used_generator() -> UiDescriptionReader {
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let added = document.change_whole_set(|scope, _| add_used_generator(scope));
    added.expect("the generator is added and used");
    document.record_edit();
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    assert!(reader.click_mode("Generators"));
    assert!(reader.click(GENERATOR, UiClickCount::Single), "{:?}", reader.sidebar_rows());
    reader
}

/// Bksp on a generator that things use asks first, its line counting them by kind; YES deletes the generator and
/// takes it out of all of them, as one undo step.
#[test]
fn bksp_on_a_used_generator_asks_counting_its_uses_and_yes_takes_it_out_of_them() {
    let mut reader = on_used_generator();
    let uses = uses_of(setlist(&reader), section(), GENERATOR);
    assert_eq!(uses.len(), SCENES + TRACKS + CLIPS);
    reader.press(Key::Backspace);
    let title = reader.subwindow_title().expect("asked first").to_string();
    assert!(title.contains(GENERATOR), "{title}");
    assert_eq!(reader.subwindow_rows(), ["Used in 1 scene, 2 tracks and 3 clips"]);
    reader.press(Key::Enter);
    assert!(!setlist(&reader).names_of(section()).iter().any(|name| name == GENERATOR));
    assert!(uses_of(setlist(&reader), section(), GENERATOR).is_empty(), "nothing uses it");
    assert_eq!(setlist(&reader).check_references(), Ok(()), "nothing names it");
    reader.press(UNDO_KEY);
    assert_eq!(uses_of(setlist(&reader), section(), GENERATOR), uses, "one undo brings all back");
}

/// ESC on the question about a generator that things use deletes nothing.
#[test]
fn esc_on_the_question_about_a_used_generator_deletes_nothing() {
    let mut reader = on_used_generator();
    let before = setlist(&reader).clone();
    reader.press(Key::Backspace);
    assert!(reader.subwindow_title().is_some(), "asked first");
    reader.press(Key::Escape);
    assert_eq!(*setlist(&reader), before, "the set stays as it was");
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Import MIDI file dialog: its Step size steps through its sizes and `Bksp` leaves it to the file, and its
//! Chords switch between their two words.

use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::import::MidiImport;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_strings::text::{importing, labels};

use crate::dialogs::import::ImportDialog;
use crate::keybindings::ImportDialog as Keys;
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;

/// The rows above the Step size: the song's name, the longest pattern and the three switches.
const ROWS_ABOVE_STEP_SIZE: usize = 5;

/// The dialog importing the MIDI file of a set's own song, with the cursor on its Step size.
fn on_step_size() -> Tracker {
    let mut tracker = Scenario::GROUPED_PATTERNS.on_patterns();
    let document = &tracker.app.session.document;
    let song = document.current_song_name().to_string();
    let realizer = SongRealizer::new(document.setlist(), document.song(), Some(TEST_SEED));
    let grid = realizer.render().expect("the song renders");
    let (_, bytes) = song_file(&grid, &song, SongFileKind::GeneralMidi).expect("the file writes");
    let import = MidiImport::new(&bytes).expect("the file reads back");
    let dialog = ImportDialog::new(&tracker.app, import, &song);
    tracker.app.show_dialog(Box::new(dialog));
    tracker.process_requests();
    for _ in 0..ROWS_ABOVE_STEP_SIZE {
        tracker.press(keys::DOWN);
    }
    tracker
}

fn step_size(tracker: &Tracker) -> String {
    Screen::of(tracker).value_beside(labels::MSG_STEP_SIZE_LABEL).unwrap_or_default()
}

#[test]
fn the_step_size_steps_through_its_sizes_and_backspace_leaves_it_to_the_file() {
    let mut tracker = on_step_size();
    let found = step_size(&tracker);
    assert!(found.starts_with(importing::MSG_IMPORT_AUTO), "{found}");
    press(&mut tracker, &Keys::LESS);
    assert_eq!(step_size(&tracker), found, "nothing comes before the file's own");
    let offered = ["1/32", "1/16", "1/8", "1/4"];
    let sizes: Vec<String> = offered
        .iter()
        .map(|_| {
            press(&mut tracker, &Keys::MORE);
            step_size(&tracker)
        })
        .collect();
    assert_eq!(sizes, offered);
    press(&mut tracker, &Keys::MORE);
    assert_eq!(step_size(&tracker), "1/4", "the longest stops it");
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(step_size(&tracker), found);
}

#[test]
fn chords_switch_between_their_two_words_and_backspace_gives_back_chords() {
    let mut tracker = on_step_size();
    go_to(&mut tracker, &[importing::MSG_IMPORT_CHORDS]);
    let chords = |tracker: &Tracker| {
        Screen::of(tracker).value_beside(importing::MSG_IMPORT_CHORDS).unwrap_or_default()
    };
    assert_eq!(chords(&tracker), importing::MSG_IMPORT_AS_CHORDS);
    press(&mut tracker, &Keys::TOGGLE);
    assert_eq!(chords(&tracker), importing::MSG_IMPORT_AS_TRACKS);
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(chords(&tracker), importing::MSG_IMPORT_AS_CHORDS);
}

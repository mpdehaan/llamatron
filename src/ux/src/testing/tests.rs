// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
use llamatron_session::navigation::focus::Focus;

use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The reader on the first track's page, opened by a double-click on its header.
fn on_track_page() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let track = "chords";
    assert!(reader.click(track, UiClickCount::Double));
    reader
}

#[test]
fn the_reader_finds_a_field_by_its_label_and_reads_its_value() {
    let reader = on_track_page();
    let transpose = 0.to_string();
    assert_eq!(reader.value("Transpose"), Some(transpose.as_str()));
    assert_eq!(
        reader.field("Groove").and_then(|field| field.source_text.as_deref()),
        Some("(from song)")
    );
    assert!(reader.field("No such field").is_none());
}

#[test]
fn the_reader_says_what_the_cursor_is_on() {
    let reader = UiDescriptionReader::new();
    let first_scene = "intro";
    assert!(matches!(reader.cursor(), Some(Focus::SceneHeader(_))));
    assert_eq!(reader.cursor_name().as_deref(), Some(first_scene));
}

#[test]
fn the_reader_says_which_tab_is_chosen() {
    let mut reader = on_track_page();
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    assert!(reader.click("MIDI CCs", UiClickCount::Single));
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
}

#[test]
fn the_reader_finds_the_cell_of_a_clip_by_its_track_and_scene() {
    let reader = UiDescriptionReader::new();
    let (bass, lead, intro, bounce) = ("bass", "lead", "intro", "bounce");
    let clip = reader.clip(bass, intro).expect("the bass plays in the intro");
    assert_eq!(clip.name, bounce);
    assert_eq!(clip.marks, "×8");
    assert!(reader.clip(lead, intro).is_none());
}

#[test]
fn the_reader_moves_the_cursor_to_a_named_row_without_counting_presses() {
    let mut reader = on_track_page();
    assert!(reader.move_to("Accent"));
    assert_eq!(reader.cursor(), Some(reader.field_place(Some("Notes"), "Accent")));
    assert!(reader.move_to("Name"));
    assert!(!reader.move_to("No such field"));
}

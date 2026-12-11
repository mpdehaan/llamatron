// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sample pages' own tests, which go with the fixtures.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::description::arrange::ArrangeDescription;
use crate::description::details::{DetailsDescription, FieldControl};
use crate::description::info_bar::InfoBarDescription;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::sidebar::SidebarDescription;
use crate::description::top_bar::TopBarDescription;
use crate::keys::constants::{
    DOWN, ENTER, ESCAPE, LEFT, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT, RIGHT_BRACKET, UP,
};
use crate::lights::LightReport;
use crate::sample_pages::sample_file::SampleFile;
use crate::testing::DescriptionReader;
use crate::window::cursor_place::CursorPlace;
use crate::window::input::ClickCount;

/// A sample file's text read into a type and written back, beside the text as it stands.
fn read_and_written<T: DeserializeOwned + Serialize>(file: SampleFile) -> (Value, Value) {
    let text = file.text().expect("the sample file is in the fixtures folder");
    let read: T = serde_json::from_str(&text)
        .unwrap_or_else(|problem| panic!("{}: {problem}", file.file_name()));
    let written = serde_json::to_value(read).expect("a description is written");
    (serde_json::from_str(&text).expect("the file is JSON"), written)
}

/// Every number a description holds under one of the keys that name a target.
fn targets(value: &Value, keys: &[&str], found: &mut Vec<u64>) {
    match value {
        Value::Object(fields) => {
            for (key, inner) in fields {
                let is_target = keys.contains(&key.as_str());
                found.extend(inner.as_u64().filter(|_| is_target));
                targets(inner, keys, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| targets(item, keys, found)),
        _ => {}
    }
}

#[test]
fn every_sample_file_reads_into_its_type_and_writes_back_the_same() {
    for file in SampleFile::ALL {
        let (text, again) = match file {
            SampleFile::TopBar => read_and_written::<TopBarDescription>(file),
            SampleFile::InfoBarRefusal => read_and_written::<InfoBarDescription>(file),
            SampleFile::Arrange => read_and_written::<ArrangeDescription>(file),
            SampleFile::SidebarPatterns => read_and_written::<SidebarDescription>(file),
            SampleFile::Lights => read_and_written::<LightReport>(file),
            SampleFile::TrackSettings
            | SampleFile::TrackMidiCcs
            | SampleFile::TrackChords
            | SampleFile::TrackArp
            | SampleFile::TrackAccompaniment
            | SampleFile::TrackMusician
            | SampleFile::TrackTiming
            | SampleFile::TrackPhrasing
            | SampleFile::TrackMoreGenerators
            | SampleFile::ClipSettings => read_and_written::<DetailsDescription>(file),
        };
        assert_eq!(text, again, "{}", file.file_name());
    }
}

#[test]
fn no_two_targets_of_one_description_share_a_number() {
    // The keys of a description that name a target of its own; the cursor names one of them.
    let target_keys = ["target", "play", "add_track", "add_scene"];
    for file in SampleFile::ALL {
        let text = file.text().expect("the sample file is in the fixtures folder");
        let mut found = Vec::new();
        targets(&serde_json::from_str(&text).expect("the file is JSON"), &target_keys, &mut found);
        let count = found.len();
        found.sort_unstable();
        found.dedup();
        assert_eq!(found.len(), count, "{}", file.file_name());
    }
}

#[test]
fn every_tab_of_the_tracks_page_keeps_the_tab_boxs_size() {
    let tabs: Vec<DetailsDescription> =
        SampleFile::TRACK_TABS.iter().map(|file| file.read()).collect();
    assert!(tabs.iter().all(|tab| tab.tab_box == tabs[0].tab_box));
}

/// Press a key until the cursor stops moving, and say where it stopped.
fn press_to_edge(reader: &mut DescriptionReader, key: &str) -> Option<CursorPlace> {
    loop {
        let before = reader.cursor();
        reader.press(key);
        if reader.cursor() == before {
            return before;
        }
    }
}

#[test]
fn the_arrows_move_over_arranges_headers_and_cells_and_stop_at_every_edge() {
    let mut reader = DescriptionReader::new();
    assert_eq!(press_to_edge(&mut reader, UP), Some(CursorPlace::Corner));
    assert_eq!(press_to_edge(&mut reader, LEFT), Some(CursorPlace::Corner));
    let last_track = "drums";
    assert_eq!(
        press_to_edge(&mut reader, RIGHT),
        Some(CursorPlace::TrackHeader(last_track.to_string()))
    );
    let last_scene = "ending";
    let corner_cell =
        CursorPlace::Clip { track: last_track.to_string(), scene: last_scene.to_string() };
    assert_eq!(press_to_edge(&mut reader, DOWN), Some(corner_cell));
}

#[test]
fn enter_or_a_double_click_on_a_clip_opens_its_page_and_on_an_empty_cell_nothing() {
    let (lead, bass, intro) = ("lead", "bass", "intro");
    let mut reader = DescriptionReader::new();
    assert!(reader.click_cell(lead, intro, ClickCount::Double));
    assert!(matches!(reader.page(), Some(PageDescription::Arrange(_))));
    assert!(reader.click_cell(bass, intro, ClickCount::Single));
    reader.press(ENTER);
    let caption = reader.details().map(|details| details.stripe.caption.clone());
    assert_eq!(caption.as_deref(), Some("EDITING CLIP: (intro, chords)"));
    reader.press(ESCAPE);
    assert!(reader.click_cell(bass, intro, ClickCount::Double));
    assert!(reader.details().is_some());
}

#[test]
fn up_and_down_move_through_a_details_pages_rows_in_the_files_order() {
    let mut reader = DescriptionReader::new();
    let track = "chords";
    reader.click(track, ClickCount::Double);
    assert_eq!(reader.cursor(), Some(CursorPlace::Tab("Track Settings".to_string())));
    reader.press(DOWN);
    assert_eq!(reader.cursor(), Some(CursorPlace::Field("Name".to_string())));
    reader.press(DOWN);
    assert_eq!(reader.cursor(), Some(CursorPlace::Field("Kind".to_string())));
    assert_eq!(press_to_edge(&mut reader, DOWN), Some(CursorPlace::Field("Velocity".to_string())));
}

#[test]
fn page_down_and_a_click_on_a_tab_show_that_tabs_sample() {
    let mut reader = DescriptionReader::new();
    let track = "chords";
    reader.click(track, ClickCount::Double);
    reader.press(PAGEDOWN);
    assert_eq!(reader.chosen_tab(), Some("MIDI CCs"));
    assert_eq!(reader.cursor(), Some(CursorPlace::Field("CC 1".to_string())));
    reader.press(PAGEUP);
    reader.press(PAGEUP);
    assert_eq!(reader.chosen_tab(), Some("Track Settings"));
    reader.click("Musician", ClickCount::Single);
    assert_eq!(reader.chosen_tab(), Some("Musician"));
    press_to_edge(&mut reader, PAGEDOWN);
    assert_eq!(reader.chosen_tab(), Some("More Generators"));
}

/// The reader on the track's Musician tab, its cursor on a gauge that starts at none.
fn on_looseness() -> DescriptionReader {
    let mut reader = DescriptionReader::new();
    let track = "chords";
    reader.click(track, ClickCount::Double);
    reader.click("Musician", ClickCount::Single);
    assert!(reader.move_to("Looseness"));
    reader
}

fn gauge_fraction(reader: &DescriptionReader, label: &str) -> Option<f64> {
    match reader.field(label)?.control {
        FieldControl::Gauge { fraction, .. } => Some(fraction),
        _ => None,
    }
}

#[test]
fn the_brackets_step_a_gauge_by_a_twentieth_and_a_step_past_its_end_is_refused() {
    let mut reader = on_looseness();
    let (none, a_twentieth) = (0.0, 0.05);
    reader.press(LEFT_BRACKET);
    assert_eq!(gauge_fraction(&reader, "Looseness"), Some(none));
    let refusal = reader.info_bar().expect("the info bar is described");
    assert!(refusal.is_refusal);
    assert_eq!(refusal.text, "the name (lead) is already in use");
    reader.press(RIGHT_BRACKET);
    assert_eq!(gauge_fraction(&reader, "Looseness"), Some(a_twentieth));
    assert_eq!(reader.value("Looseness"), Some("5%"));
    assert!(!reader.info_bar().expect("the info bar is described").is_refusal);
}

#[test]
fn a_drag_sets_a_gauge_to_the_place_dragged_to() {
    let mut reader = on_looseness();
    let place = 0.42;
    assert!(reader.drag("Loudness", place));
    assert_eq!(gauge_fraction(&reader, "Loudness"), Some(place));
    assert_eq!(reader.value("Loudness"), Some("42%"));
    assert_eq!(reader.cursor(), Some(CursorPlace::Field("Loudness".to_string())));
}

#[test]
fn enter_flips_a_toggle() {
    let mut reader = DescriptionReader::new();
    let track = "chords";
    reader.click(track, ClickCount::Double);
    assert!(reader.move_to("Mute"));
    reader.press(ENTER);
    assert_eq!(
        reader.field("Mute").map(|field| field.control.clone()),
        Some(FieldControl::Toggle { is_on: true })
    );
}

#[test]
fn a_click_and_the_arrows_move_the_sidebars_cursor() {
    let mut reader = DescriptionReader::new();
    let (first, second) = ("bounce", "drive");
    assert_eq!(reader.sidebar_cursor(), Some(CursorPlace::Row(first.to_string())));
    assert!(reader.click(second, ClickCount::Single));
    assert_eq!(reader.sidebar_cursor(), Some(CursorPlace::Row(second.to_string())));
    reader.press(UP);
    assert_eq!(reader.sidebar_cursor(), Some(CursorPlace::Row(first.to_string())));
    let first_scene = "intro";
    assert_eq!(reader.cursor(), Some(CursorPlace::SceneHeader(first_scene.to_string())));
}

#[test]
fn any_key_on_the_stress_table_changes_every_cell() {
    let mut reader = DescriptionReader::on_stress_table();
    let cells = |reader: &DescriptionReader| -> Vec<String> {
        let Some(PageDescription::List(ListDescription { rows, .. })) = reader.page() else {
            return Vec::new();
        };
        rows.iter().flat_map(|row| row.cells.iter().map(|cell| cell.text.clone())).collect()
    };
    let before = cells(&reader);
    let all_cells = 1300;
    assert_eq!(before.len(), all_cells);
    reader.press(DOWN);
    let after = cells(&reader);
    assert!(before.iter().zip(&after).all(|(was, now)| was != now));
}

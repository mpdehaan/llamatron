// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the glass, walked over the track's every tab and the clip's page: the layout rules hold, every
//! tab shows its icon, a click on a tab shows it in the same tab box, a drag on a gauge changes its value, a stepped
//! value moves no field, and a key pressed while the page slides in acts at once.

use std::collections::BTreeMap;

use llamatron_ux::sample_pages::sample_file::SampleFile;
use serde::Deserialize;

use crate::{DoorStep, PressTimes, WindowDoor};

/// Where along the gauge a drag ends, as a share of its width, the value it then shows, and the moves it takes.
const DRAGGED_TO: f64 = 0.8;
const DRAGGED_VALUE: &str = "80%";
const DRAG_MOVES: u32 = 5;
/// Steps of `]` that take a centered gauge from its middle past its end.
const STEPS_PAST_THE_END: usize = 12;

/// A box's size, or a field's place, in the page's pixels.
#[derive(Deserialize, Debug, PartialEq)]
struct Size {
    width: f64,
    height: f64,
}

#[derive(Deserialize, Debug, PartialEq)]
struct Place {
    left: f64,
    top: f64,
}

/// The tab box's size and each field's place by its label.
#[derive(Deserialize, Debug, PartialEq)]
struct FieldBoxes {
    tab_box: Option<Size>,
    fields: BTreeMap<String, Place>,
}

#[derive(Deserialize)]
struct CursorWords {
    text: Option<String>,
}

#[derive(Deserialize)]
struct DraggedValue {
    value: Option<String>,
}

fn press(door: &mut WindowDoor, keys: &[&str]) -> PressTimes {
    let keys: Vec<String> = keys.iter().map(|key| (*key).to_string()).collect();
    let count = u32::try_from(keys.len()).expect("a few keys");
    door.ask(&DoorStep::Press { keys, count })
}

/// The window opened on the first track's page, from Arrange's first scene: up to the corner, right to the track.
fn on_tracks_page() -> WindowDoor {
    let mut door = WindowDoor::open();
    press(&mut door, &["ArrowUp", "ArrowRight", "Enter"]);
    door
}

/// The window opened on the first clip's page.
fn on_clips_page() -> WindowDoor {
    let mut door = WindowDoor::open();
    press(&mut door, &["ArrowRight", "Enter"]);
    door
}

/// Each of the track's tabs in turn and then the clip's page, with what a check of each found wrong.
fn walk_details_samples(check: impl Fn(&mut WindowDoor) -> Vec<String>) -> Vec<String> {
    let mut door = on_tracks_page();
    let mut broken = Vec::new();
    for tab in SampleFile::TRACK_TABS {
        broken.extend(check(&mut door).into_iter().map(|problem| format!("{tab:?}: {problem}")));
        press(&mut door, &["PageDown"]);
    }
    let mut door = on_clips_page();
    broken.extend(check(&mut door).into_iter().map(|problem| format!("ClipSettings: {problem}")));
    broken
}

#[test]
fn every_details_sample_keeps_its_columns_aligned_to_their_measures_with_one_cursor() {
    let broken = walk_details_samples(|door| door.ask(&DoorStep::Layout));
    assert!(broken.is_empty(), "{broken:#?}");
}

#[test]
fn every_tab_shows_its_icon_before_its_name() {
    let broken = walk_details_samples(|door| door.ask(&DoorStep::TabsWithoutIcon));
    assert!(broken.is_empty(), "tabs without an icon: {broken:#?}");
}

#[test]
fn a_click_on_another_tab_shows_it_and_the_tab_box_keeps_its_size() {
    let mut door = on_tracks_page();
    let before: FieldBoxes = door.ask(&DoorStep::Boxes);
    let after: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    assert!(after.fields.contains_key("Loudness"), "{after:?}");
    assert!(before.tab_box.is_some());
    assert_eq!(before.tab_box, after.tab_box);
}

#[test]
fn a_drag_along_a_gauge_sets_its_value_to_the_place_dragged_to() {
    let mut door = on_tracks_page();
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    let step = DoorStep::Drag { label: "Loudness".into(), to: DRAGGED_TO, moves: DRAG_MOVES };
    let dragged: DraggedValue = door.ask(&step);
    assert_eq!(dragged.value.as_deref(), Some(DRAGGED_VALUE));
}

#[test]
fn stepping_a_gauge_through_its_range_moves_no_field() {
    let mut door = on_tracks_page();
    let _: FieldBoxes = door.ask(&DoorStep::Click { text: "Musician".into() });
    let before: FieldBoxes = door.ask(&DoorStep::Click { text: "Loudness".into() });
    press(&mut door, &["]"; STEPS_PAST_THE_END]);
    let stepped: FieldBoxes = door.ask(&DoorStep::Boxes);
    assert_eq!(before, stepped);
}

#[test]
fn a_key_pressed_while_the_page_slides_in_acts_at_once() {
    let mut door = WindowDoor::open();
    press(&mut door, &["ArrowUp", "ArrowRight"]);
    let keys = ["Enter", "ArrowDown", "ArrowDown"];
    let timed = press(&mut door, &keys);
    assert_eq!(timed.unchanged, 0, "{timed}");
    assert_eq!(usize::try_from(timed.painted_first).ok(), Some(keys.len()), "{timed}");
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some("Kind"));
}

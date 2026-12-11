// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A details page on the glass: it covers the page area whole, with its stripe and breadcrumbs, when it opens and
//! after it closes; a click on a tab shows it in the same tab box, a drag on a gauge changes its value, a stepped value
//! moves no field, and a key pressed while the page slides in acts at once.

use std::collections::BTreeMap;

use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use serde::Deserialize;

use crate::{DoorStep, PageDoor};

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

/// The window opened on the first track's page, from Arrange's first scene: up to the corner, right to the track.
fn on_tracks_page() -> PageDoor {
    let mut door = PageDoor::headless();
    door.press(&["ArrowUp", "ArrowRight", "Enter"]);
    door
}

/// How the page area is covered: the glass shown whole inside it, nothing scrolled, how many of Arrange's headers
/// and cells show, the stripe's caption and the breadcrumbs.
#[derive(Deserialize, Debug)]
struct Covering {
    is_inside: bool,
    scrolled: f64,
    arrange_shown: u32,
    stripe: String,
    breadcrumbs: Vec<String>,
}

/// What is wrong with a details page as it covers the page area, each problem after the moment it was found at.
fn details_page_problems(moment: &str, covering: &Covering) -> Vec<String> {
    let problems = [
        (!covering.is_inside, "its glass is not whole inside the page area"),
        (covering.scrolled.abs() > f64::EPSILON, "the page area or its glass is scrolled"),
        (covering.arrange_shown > 0, "part of Arrange shows on it"),
        (covering.stripe.is_empty(), "it shows no stripe"),
        (covering.breadcrumbs.is_empty(), "it shows no breadcrumbs"),
    ];
    let found = problems.into_iter().filter(|(is_wrong, _)| *is_wrong);
    found.map(|(_, problem)| format!("{moment}: {problem}: {covering:?}")).collect()
}

#[test]
fn every_details_page_covers_the_page_area_whole_with_its_stripe_and_breadcrumbs_when_opened_and_closed(
) {
    let mut broken = Vec::new();
    for file in SampleFile::TRACK_TABS.into_iter().chain([SampleFile::ClipSettings]) {
        let mut door = PageDoor::headless_on(Some(SampleStart::File(file)));
        let opened: Covering = door.ask(&DoorStep::Covering);
        broken.extend(details_page_problems(&format!("{file:?} opened"), &opened));
        door.press(&["Escape"]);
        let closed: Covering = door.ask(&DoorStep::Covering);
        if !closed.is_inside || closed.scrolled.abs() > f64::EPSILON {
            broken.push(format!(
                "{file:?} closed: Arrange's glass is not whole in place: {closed:?}"
            ));
        }
        door.press(&["ArrowUp", "ArrowRight", "Enter"]);
        let reopened: Covering = door.ask(&DoorStep::Covering);
        broken.extend(details_page_problems(&format!("{file:?} opened from Arrange"), &reopened));
    }
    assert!(broken.is_empty(), "{broken:#?}");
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
    door.press(&["]"; STEPS_PAST_THE_END]);
    let stepped: FieldBoxes = door.ask(&DoorStep::Boxes);
    assert_eq!(before, stepped);
}

#[test]
#[ignore = "opens the real window, whose frames it times: run by make -f Makefile.dev test-window"]
fn a_key_pressed_while_the_page_slides_in_acts_at_once() {
    let mut door = PageDoor::in_window();
    door.press(&["ArrowUp", "ArrowRight"]);
    let keys = ["Enter", "ArrowDown", "ArrowDown"];
    let timed = door.press(&keys);
    assert_eq!(timed.unchanged, 0, "{timed}");
    assert_eq!(usize::try_from(timed.painted_first).ok(), Some(keys.len()), "{timed}");
    let cursor: CursorWords = door.ask(&DoorStep::Cursor);
    assert_eq!(cursor.text.as_deref(), Some("Kind"));
}

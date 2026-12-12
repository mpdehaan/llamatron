// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange on the glass: its grid scrolls under the tracks' headers and beside the Scenes column, which stay in
//! place; every row, the row that adds a scene among them, is drawn whole; the gear over its glass, there alone, opens
//! the song's settings; every name carries its whole for the
//! mouse-over, and one too long for its cell ends in "…".

use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use llamatron_ux::window::page_address::PageAddress;
use serde::Deserialize;

use crate::{DoorStep, PageBox, PageDoor};

/// Every word on the glass.
#[derive(Deserialize)]
struct GlassWords {
    text: String,
}

/// A button pressed by what it says under the pointer: what went wrong where no button says it.
#[derive(Deserialize)]
struct PressedButton {
    error: Option<String>,
}

/// Two places this close are one place: the engine places boxes on fractions of a pixel.
const SAME_PLACE: f64 = 0.5;
/// The fewest rows Arrange's grid has: the headers', a scene's and the row that adds a scene.
const LEAST_ROWS: usize = 3;
/// What the gear over Arrange's glass says under the pointer.
const SONG_SETTINGS: &str = "Song settings";

/// Where the first track's header and the first scene's header stand.
#[derive(Deserialize, Debug)]
struct HeaderPlaces {
    header: Option<PageBox>,
    scene: Option<PageBox>,
}

/// How far the grid scrolled down and across, the headers' places before and after, and how many cells each of its
/// rows holds, top to bottom.
#[derive(Deserialize, Debug)]
struct GridScroll {
    down: f64,
    across: f64,
    before: HeaderPlaces,
    after: HeaderPlaces,
    rows: Vec<usize>,
}

/// A name on the glass: its text, what it carries for the mouse-over, whether it is cut, and whether a cut ends in
/// "…".
#[derive(Deserialize, Debug)]
struct ShownName {
    text: String,
    title: String,
    is_cut: bool,
    ends_in_cut: bool,
}

fn is_same(one: f64, other: f64) -> bool {
    (one - other).abs() < SAME_PLACE
}

#[test]
fn the_grid_scrolled_down_and_across_leaves_the_headers_and_the_scenes_column_in_place() {
    let mut door = PageDoor::headless();
    let scrolled: GridScroll = door.ask(&DoorStep::ScrollGrid);
    let (Some(header), Some(header_after)) = (scrolled.before.header, scrolled.after.header) else {
        panic!("the tracks' headers are shown: {scrolled:?}");
    };
    let (Some(scene), Some(scene_after)) = (scrolled.before.scene, scrolled.after.scene) else {
        panic!("the scenes' headers are shown: {scrolled:?}");
    };
    assert!(scrolled.down > 0.0, "the grid scrolls down: {scrolled:?}");
    assert!(
        is_same(header.top, header_after.top),
        "the tracks' headers stay at the top: {scrolled:?}"
    );
    assert!(
        is_same(scene.left, scene_after.left),
        "the Scenes column stays at the left: {scrolled:?}"
    );
    if scrolled.across > 0.0 {
        assert!(
            !is_same(header.left, header_after.left),
            "the headers follow the grid across: {scrolled:?}"
        );
    }
}

#[test]
fn every_name_carries_its_whole_and_one_too_long_ends_in_a_cut() {
    let mut door = PageDoor::headless();
    let names: Vec<ShownName> = door.ask(&DoorStep::Names);
    assert!(!names.is_empty());
    let wrong: Vec<&ShownName> = names
        .iter()
        .filter(|name| name.title != name.text || (name.is_cut && !name.ends_in_cut))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_song_settings_gear_stands_over_arrange_alone_and_opens_the_current_songs_page() {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    let Some(PageAddress::Item { name: song, .. }) = sample.current_song() else {
        panic!("the samples hold a song");
    };
    let mut door = PageDoor::headless();
    let pressed: PressedButton = door.ask(&DoorStep::Button { hint: SONG_SETTINGS.into() });
    assert!(pressed.error.is_none(), "the gear stands over Arrange: {:?}", pressed.error);
    let opened: GlassWords = door.ask(&DoorStep::Shown);
    assert!(opened.text.contains(&song), "the song's page names {song}: {}", opened.text);
    let over_a_page: PressedButton = door.ask(&DoorStep::Button { hint: SONG_SETTINGS.into() });
    assert!(over_a_page.error.is_some(), "no gear stands over a page");
}

#[test]
fn every_row_of_the_grid_the_headers_and_the_row_that_adds_a_scene_among_them_is_drawn_whole() {
    let mut door = PageDoor::headless();
    let scrolled: GridScroll = door.ask(&DoorStep::ScrollGrid);
    let first = scrolled.rows.first().copied().unwrap_or_default();
    assert!(scrolled.rows.len() >= LEAST_ROWS && first > 1, "{scrolled:?}");
    assert!(scrolled.rows.iter().all(|cells| *cells == first), "{scrolled:?}");
}

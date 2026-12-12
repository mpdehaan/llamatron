// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange on the tour: its grid scrolls under the tracks' headers and beside the Scenes column, which stay in place;
//! every row, the row that adds a scene among them, is drawn whole; each "+" stands in its cell's middle; the gear at
//! the right end of the headers opens the song's settings, by a click and by ENTER; every name carries its whole for the mouse-over,
//! and one too long for its cell ends in "…".

use llamatron_ux::description::arrange::ArrangeDescription;
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use llamatron_ux::window::page_address::PageAddress;
use serde::Deserialize;
use serde_json::Value;

use crate::tour::Tour;
use crate::{DoorStep, PageBox};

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
/// How far a "+" may stand from its cell's middle (the user, 2026-12-12), in pixels.
const ONE_PIXEL: f64 = 1.0;
/// The class of a track's header, and the kinds of track (the drum tracks and the others), each with its "+".
const TRACK_HEADER: &str = "track-header";
const TRACK_KINDS: usize = 2;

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

/// A cell that adds a track or a scene, by its classes, and how far its "+" stands from the cell's middle, across and
/// down, in pixels.
#[derive(Deserialize, Debug)]
struct Plus {
    cell: String,
    across: f64,
    down: f64,
}

fn is_same(one: f64, other: f64) -> bool {
    (one - other).abs() < SAME_PLACE
}

pub(crate) fn the_grid_scrolls_under_its_headers_beside_its_scenes_and_draws_every_row_whole(
    tour: &mut Tour,
) {
    let scrolled: GridScroll = tour.ask(&DoorStep::ScrollGrid);
    let first = scrolled.rows.first().copied().unwrap_or_default();
    let is_whole = scrolled.rows.len() >= LEAST_ROWS && first > 1;
    tour.expect(
        is_whole && scrolled.rows.iter().all(|cells| *cells == first),
        format!("{scrolled:?}"),
    );
    let (Some(header), Some(header_after)) = (scrolled.before.header, scrolled.after.header) else {
        return tour.fault(format!("the tracks' headers are not shown: {scrolled:?}"));
    };
    let (Some(scene), Some(scene_after)) = (scrolled.before.scene, scrolled.after.scene) else {
        return tour.fault(format!("the scenes' headers are not shown: {scrolled:?}"));
    };
    tour.expect(scrolled.down > 0.0, format!("the grid does not scroll down: {scrolled:?}"));
    tour.expect(
        is_same(header.top, header_after.top),
        format!("the tracks' headers leave the top: {scrolled:?}"),
    );
    tour.expect(
        is_same(scene.left, scene_after.left),
        format!("the Scenes column leaves the left: {scrolled:?}"),
    );
    let is_followed = scrolled.across <= 0.0 || !is_same(header.left, header_after.left);
    tour.expect(is_followed, format!("the headers do not follow the grid across: {scrolled:?}"));
}

pub(crate) fn each_plus_stands_in_the_middle_of_its_cell(tour: &mut Tour) {
    let pluses: Vec<Plus> = tour.ask(&DoorStep::Pluses);
    let kinds = pluses.iter().filter(|plus| plus.cell.contains(TRACK_HEADER)).count();
    tour.expect(kinds == TRACK_KINDS && pluses.len() > kinds, format!("{pluses:?}"));
    let off: Vec<&Plus> = pluses
        .iter()
        .filter(|plus| plus.across.abs() > ONE_PIXEL || plus.down.abs() > ONE_PIXEL)
        .collect();
    tour.expect(off.is_empty(), format!("a \"+\" stands off its cell's middle: {off:?}"));
}

pub(crate) fn every_name_carries_its_whole_and_one_too_long_ends_in_a_cut(tour: &mut Tour) {
    let names: Vec<ShownName> = tour.ask(&DoorStep::Names);
    tour.expect(!names.is_empty(), "Arrange shows no names");
    let wrong: Vec<&ShownName> = names
        .iter()
        .filter(|name| name.title != name.text || (name.is_cut && !name.ends_in_cut))
        .collect();
    tour.expect(wrong.is_empty(), format!("{wrong:#?}"));
}

pub(crate) fn the_corners_gear_opens_the_current_songs_page(tour: &mut Tour) {
    let sample: SidebarSample = SampleFile::Sidebar.read();
    let Some(PageAddress::Item { name: song, .. }) = sample.current_song() else {
        panic!("the samples hold a song");
    };
    let pressed: PressedButton = tour.ask(&DoorStep::Button { hint: SONG_SETTINGS.into() });
    tour.expect(
        pressed.error.is_none(),
        format!("no gear stands in Arrange's corner: {:?}", pressed.error),
    );
    let opened = tour.walk_page(&format!("song {song}")).shown.text;
    tour.expect(opened.contains(&song), format!("the song's page does not name {song}: {opened}"));
    // The gear's page is reached by keys too: ENTER on the gear, past the last track's header and its "+".
    let arrange: ArrangeDescription = SampleFile::Arrange.read();
    let last_track = arrange.tracks().last().expect("the samples hold a track");
    tour.click(&last_track.name);
    tour.press(&["ArrowRight", "ArrowRight", "Enter"]);
    let by_keys = tour.stop().shown.text;
    tour.expect(
        by_keys.contains(&song),
        format!("ENTER on the corner does not open the song's page: {by_keys}"),
    );
    let _: Value = tour.ask(&DoorStep::Back);
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange on the tour: its grid scrolls under the tracks' headers and beside the Scenes column, which stay in place;
//! every row, the row that adds a scene among them, is drawn whole; on a set of each shape the arrows reach each kind of track's
//! "+" column and the "+" row, each scrolled into view, each "+" in its cell's middle; the gear at
//! the right end of the headers opens the song's settings, by a click and by ENTER; every name carries its whole for the mouse-over,
//! and one too long for its cell ends in "…"; a scene's header dragged onto another scene takes its place.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use llamatron_model::commands::bars::SIDEBAR_FOOT;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::dragging::LandingKind;
use llamatron_session::navigation::focus::Focus;
use llamatron_tests::sets::every_set;
use llamatron_ux::actions::hint;
use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::description::page::UiPageDescription;
use llamatron_ux::testing::{window_of, UiDescriptionReader};
use llamatron_ux::window::targets::UiTargetId;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{ARRANGE_KEY, DOWN, ENTER, LEFT, PICTURES_WINDOW, RENAME, RIGHT, UNDO, UP};
use crate::tour::UiTour;
use crate::{arrange_in_use, least_window, UiDoorStep, UiMarkScroll, UiPageBox, UiScrolledPlace};

/// How many presses of Right take Arrange's cursor from a scene's header to a place in its row, the "+" columns among
/// the places counted: the scene by its row from the top; none where its row holds no such place.
pub(crate) fn rights_to(
    arrange: &UiArrangeDescription,
    scene: usize,
    place: &Focus,
) -> Option<usize> {
    // The grid's first lines are the halves of the tracks' headers, each scene's row after them.
    let row = arrange.grid().into_iter().nth(scene + TrackHalf::ALL.len())?;
    row.iter().position(|cell| cell.as_ref().is_some_and(|(_, at)| at == place))
}

/// The place of the clip at a scene's row, by its row from the top, and a track, by its column among the tracks;
/// none where Arrange has no such scene or track.
pub(crate) fn clip_place(
    arrange: &UiArrangeDescription,
    scene: usize,
    column: usize,
) -> Option<Focus> {
    let track = arrange.tracks().nth(column)?.id;
    Some(Focus::Clip { track, scene: arrange.scenes.get(scene)?.header.id })
}

/// A button pressed by what it says under the pointer: what went wrong where no button says it.
#[derive(Deserialize)]
struct UiPressedButton {
    error: Option<String>,
}

/// Two places this close are one place: the engine places boxes on fractions of a pixel.
const SAME_PLACE: f64 = 0.5;
/// The fewest rows Arrange's grid has: the headers', a scene's and the row that adds a scene.
const LEAST_ROWS: usize = 3;
/// What the gear over Arrange's glass says under the pointer.
const SONG_SETTINGS: &str = "Song settings";
/// A song's name of the most characters a name has.
const LONGEST_NAME: &str = "this song named at full length";
/// How far a "+" may stand from its cell's middle (the user, 2026-12-12), in pixels.
const ONE_PIXEL: f64 = 1.0;
/// The class of a track's header, and the kinds of track (the drum tracks and the others), each with its "+".
const TRACK_HEADER: &str = "track-header";
const TRACK_KINDS: usize = 2;

/// Where the first track's header and the first scene's header stand.
#[derive(Deserialize, Debug)]
struct UiHeaderPlaces {
    header: Option<UiPageBox>,
    scene: Option<UiPageBox>,
}

/// How far the grid scrolled down and across, the headers' places before and after, and how many cells each of its
/// rows holds, top to bottom.
#[derive(Deserialize, Debug)]
struct UiGridScroll {
    down: f64,
    across: f64,
    before: UiHeaderPlaces,
    after: UiHeaderPlaces,
    rows: Vec<usize>,
}

/// A name on the glass: its text, what it carries for the mouse-over, whether it is cut, and whether a cut ends in
/// "…".
#[derive(Deserialize, Debug)]
struct UiShownName {
    text: String,
    title: String,
    is_cut: bool,
    ends_in_cut: bool,
}

/// A cell that adds a track or a scene, by its classes, and how far its "+" stands from the cell's middle, across and
/// down, in pixels.
#[derive(Deserialize, Debug)]
struct UiPlus {
    cell: String,
    across: f64,
    down: f64,
}

/// What Arrange's cursor is on: the grid's cell under it, none where the cursor is off the grid.
#[derive(Deserialize)]
struct UiArrangeCursor {
    arrange_cell: Option<UiGridCursor>,
}

/// The grid's cell the cursor is on: its target, what it shows, and whether it stands whole inside the grid's box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiGridCursor {
    target: String,
    text: String,
    is_seen: bool,
}

/// What the window draws of a drag over the glass: the name on the block on the pointer, whether the block is as
/// large as the thing dragged, as a clip where that came from the sidebar, or one row high for a box of settings and
/// leaves more than half of the landing's outline seen, and is under the pointer; whether the place it came from is
/// marked, the kind of the move's bar, where there is one, and whether it is on the edge of the place dragged onto that
/// its kind names, whether a box is outlined as where it would be dropped and whether the place dragged onto is drawn
/// so, and whether the pointer says it cannot land.
#[derive(Deserialize, Debug)]
pub(crate) struct UiDragShown {
    name: Option<String>,
    is_its_size: bool,
    is_at_pointer: bool,
    is_from_marked: bool,
    bar: Option<LandingKind>,
    is_bar_on_edge: bool,
    is_outlined: bool,
    is_onto_outlined: bool,
    cannot_land: bool,
}

impl UiDragShown {
    /// Whether the drag of the thing named is drawn as one landing before or after the place under the pointer: its
    /// block on the pointer, the place it came from marked, the bar of that kind on that edge of the place, no box
    /// outlined, and the pointer not saying it cannot land.
    pub(crate) fn is_bar_drawn(&self, carried: &str, kind: LandingKind) -> bool {
        self.is_block_drawn(carried)
            && self.is_from_marked
            && self.bar == Some(kind)
            && self.is_bar_on_edge
            && !self.is_outlined
            && !self.cannot_land
    }

    /// Whether the drag of the thing named is drawn as one that cannot land: its block on the pointer, the place it came
    /// from marked, no place marked as where it would land, and the pointer saying it cannot land.
    pub(crate) fn is_refusal_drawn(&self, carried: &str) -> bool {
        self.is_block_drawn(carried)
            && self.is_from_marked
            && self.bar.is_none()
            && !self.is_outlined
            && self.cannot_land
    }

    /// Whether the block on the pointer names the thing dragged, as large as it is.
    fn is_block_drawn(&self, carried: &str) -> bool {
        self.name.as_deref() == Some(carried) && self.is_its_size && self.is_at_pointer
    }

    /// Whether the drag of the thing named is drawn as one dropped onto the place under the pointer: its block on the
    /// pointer, the place it came from marked, no bar, the place outlined heavy, and the pointer not saying it cannot
    /// land.
    pub(crate) fn is_outline_drawn(&self, carried: &str) -> bool {
        self.is_block_drawn(carried)
            && self.is_from_marked
            && self.bar.is_none()
            && self.is_onto_outlined
            && !self.cannot_land
    }
}

/// The scenes' names after a drag was let go.
#[derive(Deserialize, Debug)]
struct UiDroppedScenes {
    scenes: Vec<String>,
}

/// The scene the tour drags the first onto, by its place from 0: the third.
const DROPPED_ON: usize = 2;
/// The stop of the tour with a scene's drag held over Arrange.
const SCENE_DRAGGED: &str = "a scene dragged";
/// The stops of the cursor on each half of a track's header.
const UPPER_HALF: &str = "a track's upper half";
const LOWER_HALF: &str = "a track's lower half";

/// The cursor on each half of the first track's header, put there by a click on the track's name and then Down, each
/// pictured: the cursor lights the half it is on across the header's whole width.
pub(crate) fn the_cursor_on_either_half_of_a_tracks_header_is_pictured(tour: &mut UiTour) {
    let track = crate::test_arrange().tracks().next().map(|track| track.name.clone());
    tour.click(&track.unwrap_or_default());
    tour.stop_named(UPPER_HALF);
    tour.press(&[DOWN]);
    tour.stop_named(LOWER_HALF);
}

fn is_same(one: f64, other: f64) -> bool {
    (one - other).abs() < SAME_PLACE
}

/// At the least size: the grid scrolls under its headers beside its scenes, every row whole, and its scroll marks show
/// where it holds more than the glass shows, down and across, each block dragging the grid.
pub(crate) fn the_grid_scrolls_under_its_headers_beside_its_scenes_and_draws_every_row_whole(
    tour: &mut UiTour,
) {
    let scrolled: UiGridScroll = tour.ask(&UiDoorStep::ScrollGrid);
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
    for across in [false, true] {
        let marked: UiMarkScroll =
            tour.ask(&UiDoorStep::ScrollMark { place: UiScrolledPlace::Arrange, across });
        tour.expect(
            marked.is_right(),
            format!("Arrange's scroll mark, across {across}: {marked:?}"),
        );
    }
}

/// An arrow pressed until the cursor stops moving: each grid cell it stood on after each press that moved it, in
/// order, none where it left the grid.
pub(crate) fn press_until_the_cursor_stops(
    tour: &mut UiTour,
    key: &str,
) -> Vec<Option<UiGridCursor>> {
    let stops: Vec<UiArrangeCursor> = tour.press_until_stopped(key);
    stops.into_iter().map(|cursor| cursor.arrange_cell).collect()
}

/// Right from where Left past the glass's edge left the keys in the sidebar, until the cursor stands on Arrange again:
/// once from the list, or along the foot's buttons where the list has no rows.
fn right_back_to_the_glass(tour: &mut UiTour) {
    for _ in 0..=SIDEBAR_FOOT.commands().count() {
        tour.press(&[RIGHT]);
        let cursor: UiArrangeCursor = tour.ask(&UiDoorStep::Cursor);
        if cursor.arrange_cell.is_some() {
            return;
        }
    }
}

/// The targets of the places of each row of the set's Arrange as the window describes it, the rows of the headers'
/// upper and lower halves first and the row that adds a scene last.
fn grid_rows(set: &Path) -> Vec<Vec<String>> {
    let reader = UiDescriptionReader::of(window_of(set));
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
        return Vec::new();
    };
    let targets = |row: Vec<_>| row.into_iter().flatten().map(|(target, _)| target_text(target));
    arrange.grid().into_iter().map(|row| targets(row).collect()).collect()
}

/// A target as the page marks the element it stands for.
fn target_text(target: UiTargetId) -> String {
    target.0.to_string()
}

/// The targets of the grid's cells the cursor stood on, the places off the grid left out.
fn targets_of(stops: &[Option<UiGridCursor>]) -> Vec<String> {
    stops.iter().flatten().map(|cell| cell.target.clone()).collect()
}

/// How much a set's Arrange shows: its scenes, and the tracks of each group.
struct UiArrangeSize {
    scenes: usize,
    tracks: Vec<usize>,
}

impl UiArrangeSize {
    fn of_set(set: &Path) -> Option<UiArrangeSize> {
        let reader = UiDescriptionReader::of(window_of(set));
        let Some(UiPageDescription::Arrange(arrange)) = reader.page() else { return None };
        let tracks = arrange.track_groups.iter().map(|group| group.tracks.len()).collect();
        Some(UiArrangeSize { scenes: arrange.scenes.len(), tracks })
    }

    /// Which of its parts are empty, the scenes and then each group of tracks: the grid of each is another.
    fn empty_parts(&self) -> Vec<bool> {
        [&[self.scenes], &self.tracks[..]].concat().iter().map(|count| *count == 0).collect()
    }
}

/// One set of each shape Arrange has, of the demos and the tests' sets: the first with each choice of empty parts, the
/// one with the most scenes, and the one with the most tracks.
fn a_set_of_each_shape() -> Vec<PathBuf> {
    let sized: Vec<(PathBuf, UiArrangeSize)> = every_set()
        .into_iter()
        .filter_map(|set| UiArrangeSize::of_set(&set).map(|size| (set, size)))
        .collect();
    let mut shapes = BTreeSet::new();
    let mut chosen: BTreeSet<PathBuf> = sized
        .iter()
        .filter(|(_, size)| shapes.insert(size.empty_parts()))
        .map(|(set, _)| set.clone())
        .collect();
    let longest = sized.iter().max_by_key(|(_, size)| size.scenes);
    let widest = sized.iter().max_by_key(|(_, size)| size.tracks.iter().sum::<usize>());
    chosen.extend(longest.into_iter().chain(widest).map(|(set, _)| set.clone()));
    chosen.into_iter().collect()
}

/// A set of each shape of Arrange, dropped on the window in turn: its Arrange walked by the arrows, every cell the
/// cursor is on scrolled whole into view; each "+" in its cell's middle; a drop between two places landing on the
/// nearer; each clip showing its pattern's picture.
pub(crate) fn on_a_set_of_each_shape_the_arrows_reach_each_plus_in_view_in_its_cells_middle(
    tour: &mut UiTour,
) {
    for set in a_set_of_each_shape() {
        open_dropped(tour, &set);
        let shown = set.display().to_string();
        the_arrows_reach_each_plus_in_view(tour, &shown, &grid_rows(&set));
        each_plus_is_in_its_cells_middle(tour, &shown);
        a_drop_between_two_places_lands_on_the_nearer(tour, &shown);
        each_clip_shows_its_patterns_picture(tour, &set);
    }
}

/// Every clip of a set's Arrange draws a picture, and no other box does.
fn each_clip_shows_its_patterns_picture(tour: &mut UiTour, set: &Path) {
    let reader = UiDescriptionReader::of(window_of(set));
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else {
        return;
    };
    let cells = arrange.scenes.iter().flat_map(|row| &row.cells);
    let clips: Vec<UiTargetId> =
        cells.filter(|cell| cell.clip.is_some()).map(|cell| cell.target).collect();
    let pictured: Vec<UiTargetId> = arrange_in_use::boxes(tour)
        .into_iter()
        .filter(|shown| shown.has_picture)
        .map(|shown| shown.target)
        .collect();
    tour.expect(pictured == clips, format!("{}: {pictured:?} of {clips:?}", set.display()));
}

/// Arrange walked by the arrows as a person walks it (3262): Right from where the cursor starts (the first scene's
/// header, else the corner) through every cell of its row and each kind's `+` column; Up the drums' `+` column to the
/// headers; Left along them through every track and the others' `+` to the corner; Down the Scenes column to the `+`
/// that adds a scene; every cell the cursor stands on in view.
fn the_arrows_reach_each_plus_in_view(tour: &mut UiTour, shown: &str, rows: &[Vec<String>]) {
    let header_rows = TrackHalf::ALL.len();
    let has_scenes = rows.len() > header_rows + 1;
    let first_row = rows.get(if has_scenes { header_rows } else { 0 }).cloned().unwrap_or_default();
    let right = press_until_the_cursor_stops(tour, RIGHT);
    let expected: Vec<String> = first_row.into_iter().skip(1).collect();
    tour.expect(targets_of(&right) == expected, format!("{shown}: Right reaches {right:?}"));
    if press_until_the_cursor_stops(tour, UP).last().is_some_and(Option::is_none) {
        // Up past the headers goes to the line over the page and then to the top bar.
        tour.press(&[DOWN, DOWN]);
    }
    let left = press_until_the_cursor_stops(tour, LEFT);
    let headers = rows.first().cloned().unwrap_or_default();
    let expected: Vec<String> = headers.into_iter().rev().skip(1).collect();
    tour.expect(targets_of(&left) == expected, format!("{shown}: Left reaches {left:?}"));
    if left.last().is_some_and(Option::is_none) {
        right_back_to_the_glass(tour);
    }
    let down = press_until_the_cursor_stops(tour, DOWN);
    let add_scene = rows.last().and_then(|row| row.first()).cloned();
    let last = targets_of(&down).last().cloned();
    tour.expect(last == add_scene, format!("{shown}: Down reaches {down:?}"));
    let cells = right.iter().chain(&left).chain(&down).flatten();
    let unseen: Vec<(&str, &str)> = cells
        .filter(|cell| !cell.is_seen)
        .map(|cell| (cell.target.as_str(), cell.text.as_str()))
        .collect();
    tour.expect(unseen.is_empty(), format!("{shown}: the cursor stands out of view on {unseen:?}"));
}

/// The "+" of each kind of track over its column, and those that add a track or a scene elsewhere, each shown in its
/// cell's middle.
fn each_plus_is_in_its_cells_middle(tour: &mut UiTour, shown: &str) {
    let pluses: Vec<UiPlus> = tour.ask(&UiDoorStep::Pluses);
    let kinds = pluses.iter().filter(|plus| plus.cell.contains(TRACK_HEADER)).count();
    tour.expect(kinds == TRACK_KINDS && pluses.len() > kinds, format!("{shown}: {pluses:?}"));
    let off: Vec<&UiPlus> = pluses
        .iter()
        .filter(|plus| plus.across.abs() > ONE_PIXEL || plus.down.abs() > ONE_PIXEL)
        .collect();
    tour.expect(off.is_empty(), format!("{shown}: a \"+\" stands off its cell's middle: {off:?}"));
}

/// Every point of the room between two places side by side on Arrange's grid, as a drop there finds it, belongs to the
/// nearer of the two, so that a drag let go between boxes lands on the nearest. Each point that does not is shown with
/// the two places' targets and how far it stands from the first's box, in pixels.
fn a_drop_between_two_places_lands_on_the_nearer(tour: &mut UiTour, shown: &str) {
    let gaps: Vec<Value> = tour.ask(&UiDoorStep::Gaps);
    tour.expect(
        gaps.is_empty(),
        format!("{shown}: a drop between two places lands elsewhere: {gaps:?}"),
    );
}

/// A set file dropped on the window and opened, without saving the changes of the set open where it has some.
pub(crate) fn open_dropped(tour: &mut UiTour, set: &Path) {
    let _: Value = tour.ask(&UiDoorStep::DropFile { path: set.to_path_buf() });
    if tour.ask::<Option<Value>>(&UiDoorStep::Subwindow).is_some() {
        let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Discard) });
    }
}

pub(crate) fn every_name_carries_its_whole_and_one_too_long_ends_in_a_cut(tour: &mut UiTour) {
    let names: Vec<UiShownName> = tour.ask(&UiDoorStep::Names);
    tour.expect(!names.is_empty(), "Arrange shows no names");
    let wrong: Vec<&UiShownName> = names
        .iter()
        .filter(|name| name.title != name.text || (name.is_cut && !name.ends_in_cut))
        .collect();
    tour.expect(wrong.is_empty(), format!("{wrong:#?}"));
}

/// The song given a name of the most characters a name has, from the page its tile opens: the tile then ends it in "…",
/// the whole name under the pointer; Undo gives the song its name back.
pub(crate) fn a_songs_name_too_long_for_its_tile_ends_in_a_cut(tour: &mut UiTour) {
    let song = crate::current_song();
    let _: UiPressedButton = tour.ask(&UiDoorStep::Button { hint: SONG_SETTINGS.into() });
    tour.press(&[RENAME]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: LONGEST_NAME.to_string() });
    tour.press(&[ENTER, ARRANGE_KEY]);
    let mut at_size = |size: (u32, u32)| {
        tour.at_size(size, |tour| {
            let tile = named_tile(tour, LONGEST_NAME);
            let is_cut = tile.as_ref().is_some_and(|name| name.is_cut && name.ends_in_cut);
            tour.expect(is_cut, format!("at {size:?} the song's tile shows {tile:?}"));
            tour.picture_named(&format!("Arrange a long song's name {} wide", size.0));
        });
    };
    at_size(PICTURES_WINDOW);
    at_size(least_window());
    tour.press(&[UNDO]);
    let tile = named_tile(tour, &song);
    tour.expect(tile.is_some_and(|name| !name.is_cut), format!("no tile shows {song} whole"));
}

/// The name on Arrange whose whole text is the one given.
fn named_tile(tour: &mut UiTour, text: &str) -> Option<UiShownName> {
    let names: Vec<UiShownName> = tour.ask(&UiDoorStep::Names);
    names.into_iter().find(|name| name.title == text)
}

pub(crate) fn the_corners_gear_opens_the_current_songs_page(tour: &mut UiTour) {
    let song = crate::current_song();
    let pressed: UiPressedButton = tour.ask(&UiDoorStep::Button { hint: SONG_SETTINGS.into() });
    tour.expect(
        pressed.error.is_none(),
        format!("no gear stands in Arrange's corner: {:?}", pressed.error),
    );
    let opened = tour.walk_page(&format!("song {song}")).shown.text;
    tour.expect(opened.contains(&song), format!("the song's page does not name {song}: {opened}"));
    // The gear's page is reached by keys too: ENTER on the gear, in the upper-left corner left of the first track.
    let arrange = crate::test_arrange();
    let first_track = arrange.tracks().next().expect("the tests' set holds a track");
    tour.click(&first_track.name);
    tour.press(&[LEFT, "Enter"]);
    let by_keys = tour.stop().shown.text;
    tour.expect(
        by_keys.contains(&song),
        format!("ENTER on the corner does not open the song's page: {by_keys}"),
    );
    crate::details::a_double_click_on_a_number_opens_its_box_with_the_caret_in_it(tour);
    crate::details::letters_typed_into_a_box_are_each_drawn_alone(tour);
    let _: Value = tour.ask(&UiDoorStep::Back);
}

/// A real drag of the first scene's header over the third's: on the way, a block as its header on the pointer, its
/// header marked as where it came from and a move's bar on the edge after the third scene, no box outlined, the stop
/// pictured; let go, the first scene then third, and Undo puts it back.
pub(crate) fn a_scene_dragged_onto_another_takes_its_place(tour: &mut UiTour) {
    let before: Vec<String> =
        crate::test_arrange().scenes.iter().map(|row| row.header.name.clone()).collect();
    let (from, onto) = (before[0].clone(), before[DROPPED_ON].clone());
    let shown: UiDragShown = tour.ask(&UiDoorStep::DragOver { from: from.clone(), onto });
    let is_drawn = shown.is_bar_drawn(&from, LandingKind::After);
    tour.expect(is_drawn, format!("the drag of {from} over the third scene is drawn: {shown:?}"));
    tour.stop_named(SCENE_DRAGGED);
    let dropped: UiDroppedScenes = tour.ask(&UiDoorStep::LetGo);
    tour.expect(
        dropped.scenes.get(DROPPED_ON) == Some(&from),
        format!("{from} dragged onto the third scene: {:?}", dropped.scenes),
    );
    tour.press(&[UNDO]);
}

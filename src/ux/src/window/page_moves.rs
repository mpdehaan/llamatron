// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The captures' few moves, and nothing beyond them: the cursor over Arrange's headers and cells, stopping at every
//! edge, and opening a track's, a scene's or a clip's page; the cursor up and down a page's rows; a gauge stepped or
//! dragged; a toggle flipped.

use llamatron_strings::text::window::ActionTitle;

use crate::description::arrange::UiArrangeDescription;
use crate::description::details::{
    UiDetailsDescription, UiFieldChoices, UiFieldControl, UiFieldDescription,
};
use crate::description::list::UiListDescription;
use crate::keys::constants::{DOWN, LEFT, RIGHT, UP};
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::field_edit::UiFieldInput;
use crate::window::page_address::UiPageAddress;

/// A gauge on a capture moves by a twentieth of its track a step, and shows its value as a whole percent.
const GAUGE_STEPS: f64 = 20.0;
const PERCENT: f64 = 100.0;

/// What a move on a page asks of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPageMove {
    Nothing,
    /// The cursor goes to a place.
    Cursor(UiCursorPlace),
    /// A page opens over the others.
    Open(UiPageAddress),
    /// Another tab is shown, the cursor where its capture puts it.
    TabShown,
    /// The input is refused; the value stays as it was.
    Refused,
    /// The cursor goes to a choice field, whose picker opens on its choices.
    Pick(UiFieldName, UiFieldChoices),
    /// The cursor goes to a place whose action, by its title, is not built yet, which the info bar says.
    NotBuilt(UiCursorPlace, &'static str),
    /// The cursor goes to a field, which an input changes.
    Edit(UiFieldName, UiFieldInput),
}

/// The place an arrow key moves the cursor to over Arrange's grid: Left and Right go on past the `+` columns' empty
/// cells to the next place on the row; Up and Down go to the place in the same column; nothing at an edge or where
/// the column holds no place.
pub fn arrange_step(
    arrange: &UiArrangeDescription,
    current: &UiCursorPlace,
    key: &str,
) -> UiPageMove {
    let grid = arrange.grid();
    let found = grid.iter().enumerate().find_map(|(row, places)| {
        let column =
            places.iter().position(|cell| cell.as_ref().is_some_and(|(_, place)| place == current));
        column.map(|column| (row, column))
    });
    let Some((row, column)) = found else {
        return UiPageMove::Nothing;
    };
    let place_at = |row: usize, column: usize| {
        grid.get(row)?.get(column)?.as_ref().map(|(_, place)| place.clone())
    };
    let cells = &grid[row];
    let reached = match key {
        UP => row.checked_sub(1).and_then(|above| place_at(above, column)),
        DOWN => place_at(row + 1, column),
        LEFT => cells[..column]
            .iter()
            .rev()
            .find_map(|cell| cell.as_ref())
            .map(|(_, place)| place.clone()),
        RIGHT => cells[column + 1..]
            .iter()
            .find_map(|cell| cell.as_ref())
            .map(|(_, place)| place.clone()),
        _ => None,
    };
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Whether a place of Arrange's grid is a button, acting on one click: the corner's gear, a `+` cell.
pub fn is_button_cell(place: &UiCursorPlace) -> bool {
    *place == UiCursorPlace::Corner || adding(place).is_some()
}

/// The cursor on a `+` cell, which says in the info bar that adding a track or a scene is not built yet; none on any
/// other place.
pub fn adding(place: &UiCursorPlace) -> Option<UiPageMove> {
    let title = match place {
        UiCursorPlace::AddTrack { .. } => ActionTitle::INSERT_TRACK,
        UiCursorPlace::AddScene => ActionTitle::INSERT_SCENE,
        _ => return None,
    };
    Some(UiPageMove::NotBuilt(place.clone(), title))
}

/// The page the corner (the song's, as the tracker's ENTER on its corner opens the song's settings), a track's header,
/// a scene's header or a clip's cell opens; a `+` cell says adding is not built yet; nothing for an empty cell or
/// anything else.
pub fn opened(
    arrange: &UiArrangeDescription,
    place: &UiCursorPlace,
    song: Option<UiPageAddress>,
) -> UiPageMove {
    match place {
        UiCursorPlace::Corner => song.map_or(UiPageMove::Nothing, UiPageMove::Open),
        UiCursorPlace::TrackHeader(track) => {
            UiPageMove::Open(UiPageAddress::Track { track: track.clone() })
        }
        UiCursorPlace::SceneHeader(scene) => {
            UiPageMove::Open(UiPageAddress::Scene { scene: scene.clone() })
        }
        UiCursorPlace::Clip { track, scene } if arrange.clip_at(track, scene).is_some() => {
            UiPageMove::Open(UiPageAddress::Clip { track: track.clone(), scene: scene.clone() })
        }
        _ => adding(place).unwrap_or(UiPageMove::Nothing),
    }
}

/// The place Up or Down moves the cursor to along a page's places in their order; nothing at either end.
pub fn step_along(
    places: &[UiCursorPlace],
    current: Option<&UiCursorPlace>,
    key: &str,
) -> UiPageMove {
    let at = current.and_then(|current| places.iter().position(|place| place == current));
    let moved = match (key, at) {
        (UP, Some(at)) => at.checked_sub(1),
        (DOWN, Some(at)) => Some(at + 1),
        _ => None,
    };
    let reached = moved.and_then(|at| places.get(at)).cloned();
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where Up or Down moves the cursor in the sidebar's list; Down where no row is chosen yet, to its first row.
pub fn sidebar_step(list: &UiListDescription, key: &str) -> UiPageMove {
    let rows: Vec<UiCursorPlace> = list.places().into_iter().map(|(_, place)| place).collect();
    match list.cursor_place() {
        None if key == DOWN => {
            rows.into_iter().next().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        current => step_along(&rows, current.as_ref(), key),
    }
}

/// A details capture's places Up and Down move over: the side shown, as the tracker's row of sides is one place above
/// its tabs; the tab shown; then its list's rows or its fields.
pub fn details_stops(details: &UiDetailsDescription) -> Vec<UiCursorPlace> {
    let labels = details.sides.iter().chain(&details.tabs);
    let chosen: Vec<UiCursorPlace> = labels
        .filter(|label| label.is_chosen)
        .map(|label| UiCursorPlace::Tab(label.title.clone()))
        .collect();
    let places = details.places().into_iter().map(|(_, place)| place);
    places
        .filter(|place| !matches!(place, UiCursorPlace::Tab(_)) || chosen.contains(place))
        .collect()
}

/// The cursor on the tab shown, where Up from a field with nothing above it goes.
pub fn tab_shown(details: &UiDetailsDescription) -> UiPageMove {
    let mut tabs =
        details_stops(details).into_iter().filter(|place| matches!(place, UiCursorPlace::Tab(_)));
    tabs.next_back().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// The picker a named choice field opens, on its choices; none for a field of another kind or whose choices are not
/// known.
pub fn picked(details: &UiDetailsDescription, name: &UiFieldName) -> Option<UiPageMove> {
    let UiFieldControl::Choice { choices: Some(choices) } = &details.field(name)?.control else {
        return None;
    };
    Some(UiPageMove::Pick(name.clone(), choices.clone()))
}

/// Move a gauge by a number of twentieths of its track; refused past either end, the value staying as it was.
pub fn step_gauge(field: &mut UiFieldDescription, twentieths: f64) -> UiPageMove {
    let UiFieldControl::Gauge { fraction, .. } = field.control else {
        return UiPageMove::Nothing;
    };
    let moved = ((fraction * GAUGE_STEPS).round() + twentieths) / GAUGE_STEPS;
    if !(0.0..=1.0).contains(&moved) {
        return UiPageMove::Refused;
    }
    set_gauge(field, moved);
    UiPageMove::Nothing
}

/// Put a gauge at a place along its track, its value shown as the whole percent.
pub fn set_gauge(field: &mut UiFieldDescription, place: f64) {
    if let UiFieldControl::Gauge { fraction, .. } = &mut field.control {
        *fraction = place.clamp(0.0, 1.0);
        field.value_text = format!("{}%", (*fraction * PERCENT).round());
    }
}

/// Flip a toggle.
pub fn flip_toggle(field: &mut UiFieldDescription) {
    if let UiFieldControl::Toggle { is_on } = &mut field.control {
        *is_on = !*is_on;
    }
}

/// The pattern a row of a page's list opens, as a clip's list of patterns does; nothing for the row that adds one or
/// for any other place.
pub fn opened_from_list(details: &UiDetailsDescription, place: &UiCursorPlace) -> UiPageMove {
    let UiCursorPlace::Row(name) = place else {
        return UiPageMove::Nothing;
    };
    let rows = details.list.iter().flat_map(|list| &list.rows);
    let is_pattern = rows.into_iter().any(|row| row.name() == name && !row.is_new_item);
    if is_pattern {
        UiPageMove::Open(UiPageAddress::pattern(name))
    } else {
        UiPageMove::Nothing
    }
}

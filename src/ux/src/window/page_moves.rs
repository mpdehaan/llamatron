// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The moves of a page's cursor: over Arrange's headers and cells, stopping at every edge, and opening a track's, a
//! scene's or a clip's page; up and down a page's rows and the sidebar's list.

use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::MSG_PATTERNS_LABEL;

use crate::actions::UiActionId;
use crate::description::arrange::UiArrangeDescription;
use crate::description::details::{UiDetailsDescription, UiFieldChoices, UiFieldControl};
use crate::description::list::UiListDescription;
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::field_edit::UiFieldInput;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::UiPageInput;

/// What a move on a page asks of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPageMove {
    Nothing,
    /// The cursor goes to a place.
    Cursor(UiCursorPlace),
    /// A page opens over the others.
    Open(UiPageAddress),
    /// Another tab is shown, the cursor where its description puts it.
    TabShown,
    /// The cursor goes to a choice field, whose picker opens on its choices.
    Pick(UiFieldName, UiFieldChoices),
    /// The cursor goes to a place whose action, by its title, is not built yet, which the status says.
    NotBuilt(UiCursorPlace, String),
    /// The cursor goes to a field, which an input changes.
    Edit(UiFieldName, UiFieldInput),
    /// The cursor goes to a place, and the action of it is done there, such as a `+` cell's adding.
    Act(UiCursorPlace, UiActionId),
    /// The cursor goes to the row that adds to the page's list, which adds there, as a More Generators tab's does.
    AddRow(UiCursorPlace),
    /// The cursor goes to a row of the page's list, which opens what it lists, as a generator on More Generators.
    OpenRow(UiCursorPlace),
    /// The cursor stays on a row of the page's list, which is taken out of it.
    RemoveRow(UiCursorPlace),
}

/// The place an arrow key moves the cursor to over Arrange's grid: Left and Right go on past the `+` columns' empty
/// cells to the next place on the row; Up and Down go to the place in the same column; nothing at an edge or where
/// the column holds no place.
fn arrange_step(arrange: &UiArrangeDescription, current: &UiCursorPlace, key: Key) -> UiPageMove {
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
        Key::Up => row.checked_sub(1).and_then(|above| place_at(above, column)),
        Key::Down => place_at(row + 1, column),
        Key::Left => cells[..column]
            .iter()
            .rev()
            .find_map(|cell| cell.as_ref())
            .map(|(_, place)| place.clone()),
        Key::Right => cells[column + 1..]
            .iter()
            .find_map(|cell| cell.as_ref())
            .map(|(_, place)| place.clone()),
        _ => None,
    };
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Whether a place of Arrange's grid is a button, acting on one click: the corner's gear, a `+` cell.
fn is_button_cell(place: &UiCursorPlace) -> bool {
    *place == UiCursorPlace::Corner || adding(place).is_some()
}

/// The cursor on a `+` cell, which adds a track or a scene there; none on any other place.
pub fn adding(place: &UiCursorPlace) -> Option<UiPageMove> {
    let action = match place {
        UiCursorPlace::AddTrack { .. } => UiActionId::AddTrack,
        UiCursorPlace::AddScene => UiActionId::AddScene,
        _ => return None,
    };
    Some(UiPageMove::Act(place.clone(), action))
}

/// The page the corner (the set's page on its Song tab, as the tracker's ENTER on its corner opens the song's settings), a track's header,
/// a scene's header or a clip's cell opens; an empty cell asks the pattern of a clip there (1516 A); a `+` cell adds;
/// nothing for anything else.
fn opened(arrange: &UiArrangeDescription, place: &UiCursorPlace) -> UiPageMove {
    match place {
        UiCursorPlace::Corner => UiPageMove::Act(place.clone(), UiActionId::SongSettings),
        UiCursorPlace::TrackHeader(track) => {
            UiPageMove::Open(UiPageAddress::Track { track: track.clone() })
        }
        UiCursorPlace::SceneHeader(scene) => {
            UiPageMove::Open(UiPageAddress::Scene { scene: scene.clone() })
        }
        UiCursorPlace::Clip { track, scene } if arrange.clip_at(track, scene).is_some() => {
            UiPageMove::Open(UiPageAddress::Clip { track: track.clone(), scene: scene.clone() })
        }
        UiCursorPlace::Clip { .. } => UiPageMove::Act(place.clone(), UiActionId::AddClip),
        _ => adding(place).unwrap_or(UiPageMove::Nothing),
    }
}

/// What an input does on Arrange, with the cursor on a place: the arrows move the cursor, ENTER or a double-click opens
/// the set's page on its Song tab (from the corner), a track's, a scene's or a clip's, a click puts the cursor on what was clicked,
/// and one click on the corner's gear or a `+` cell does what ENTER does there.
pub fn perform_on_arrange(
    arrange: &UiArrangeDescription,
    current: Option<&UiCursorPlace>,
    input: &UiPageInput,
) -> UiPageMove {
    match (input, current) {
        (UiPageInput::Key(Key::Enter), Some(current)) => opened(arrange, current),
        (UiPageInput::Key(key), Some(current)) => arrange_step(arrange, current, *key),
        (UiPageInput::Click(place, _), _) if is_button_cell(place) => opened(arrange, place),
        (UiPageInput::Click(place, UiClickCount::Double), _) => opened(arrange, place),
        (UiPageInput::Click(place, UiClickCount::Single), _) => UiPageMove::Cursor(place.clone()),
        _ => UiPageMove::Nothing,
    }
}

/// The place Up or Down moves the cursor to along a page's places in their order; nothing at either end.
pub fn step_along(
    places: &[UiCursorPlace],
    current: Option<&UiCursorPlace>,
    key: Key,
) -> UiPageMove {
    let at = current.and_then(|current| places.iter().position(|place| place == current));
    let moved = match (key, at) {
        (Key::Up, Some(at)) => at.checked_sub(1),
        (Key::Down, Some(at)) => Some(at + 1),
        _ => None,
    };
    let reached = moved.and_then(|at| places.get(at)).cloned();
    reached.map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// Where Up or Down moves the cursor in the sidebar's list; Down where no row is chosen yet, to its first row.
pub fn sidebar_step(list: &UiListDescription, key: Key) -> UiPageMove {
    let rows: Vec<UiCursorPlace> = list.places().into_iter().map(|(_, place)| place).collect();
    match list.cursor_place() {
        None if key == Key::Down => {
            rows.into_iter().next().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        current => step_along(&rows, current.as_ref(), key),
    }
}

/// A details page's places Up and Down move over: the side shown, as the tracker's row of sides is one place above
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

/// What a row of a page's list does when pressed: the row that adds one adds there, a row of a clip's list of
/// patterns opens its pattern, and any other row opens what it lists; nothing for any other place.
pub fn opened_from_list(details: &UiDetailsDescription, place: &UiCursorPlace) -> UiPageMove {
    let UiCursorPlace::Row(name) = place else {
        return UiPageMove::Nothing;
    };
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    let is_patterns = details.chosen_tab().is_some_and(|tab| tab.title == MSG_PATTERNS_LABEL);
    match rows.find(|row| row.name() == name) {
        Some(row) if row.is_new_item => UiPageMove::AddRow(place.clone()),
        Some(_) if is_patterns => UiPageMove::Open(UiPageAddress::pattern(name)),
        Some(_) => UiPageMove::OpenRow(place.clone()),
        None => UiPageMove::Nothing,
    }
}

/// The row that adds to the page's list, where it has one, which A presses from anywhere on the page.
pub fn adding_row(details: &UiDetailsDescription) -> UiPageMove {
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    let row =
        rows.find(|row| row.is_new_item).map(|row| UiCursorPlace::Row(row.name().to_string()));
    row.map_or(UiPageMove::Nothing, UiPageMove::AddRow)
}

/// `Bksp` on a row of the page's list that names an item: the item taken out of the list; nothing on the row that adds
/// one.
pub fn removed_from_list(details: &UiDetailsDescription, place: &UiCursorPlace) -> UiPageMove {
    let UiCursorPlace::Row(name) = place else {
        return UiPageMove::Nothing;
    };
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    match rows.find(|row| row.name() == name) {
        Some(row) if !row.is_new_item => UiPageMove::RemoveRow(place.clone()),
        _ => UiPageMove::Nothing,
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The moves of a page's cursor: over Arrange's headers and cells, stopping at every edge, and opening a track's, a
//! scene's or a clip's page; up and down a page's rows and the sidebar's list.

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs::PATTERNS;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::arrange::UiArrangeDescription;
use crate::description::details::{UiDetailsDescription, UiFieldControl};
use crate::description::list::UiListDescription;
use crate::window::field_edit::UiFieldInput;
use crate::window::input::UiClickCount;
use crate::window::targets::UiTargetId;
use crate::window::UiPageInput;

/// What a move on a page asks of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPageMove {
    Nothing,
    /// The cursor goes to a place.
    Cursor(Focus),
    /// A page opens over the others.
    Open(PageAddress),
    /// The cursor goes to a choice field, whose picker opens on its choices.
    Pick(FieldId, FieldPicker),
    /// The cursor goes to a place whose action, by its title, is not built yet, which the status says.
    NotBuilt(Focus, String),
    /// The cursor goes to a field, which an input changes.
    Edit(FieldId, UiFieldInput),
    /// The cursor goes to a place, and the action of it is done there, such as a `+` cell's adding.
    Act(Focus, Command),
    /// The cursor goes to the row that adds to the page's list, which adds there, as a More Generators tab's does.
    AddRow,
    /// The cursor goes to a row of the page's list, which opens what it lists, as a generator on More Generators.
    OpenRow(Focus),
    /// The cursor stays on a row of the page's list, which is taken out of it.
    RemoveRow(Focus),
}

/// The place an arrow key moves the cursor to over Arrange's grid: Left and Right go on past the `+` columns' empty
/// cells to the next place on the row; Up and Down go to the nearest place in the same column, past a row where a place
/// two lines tall stands only on the row above; nothing at an edge.
fn arrange_step(arrange: &UiArrangeDescription, current: &Focus, key: Key) -> UiPageMove {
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
        Key::Up => (0..row).rev().find_map(|above| place_at(above, column)),
        Key::Down => (row + 1..grid.len()).find_map(|below| place_at(below, column)),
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
fn is_button_cell(place: &Focus) -> bool {
    *place == Focus::Corner || adding(place).is_some()
}

/// The cursor on a `+` cell, which adds a track or a scene there; none on any other place.
pub fn adding(place: &Focus) -> Option<UiPageMove> {
    let action = match place {
        Focus::AddTrack { .. } => Command::AddTrack,
        Focus::AddScene => Command::AddScene,
        _ => return None,
    };
    Some(UiPageMove::Act(place.clone(), action))
}

/// The page the corner (the set's page on its Song tab, the song's settings), a half of a track's header (its Track or
/// its Instrument page), a scene's header or a clip's cell opens; an empty cell asks the pattern of a clip there (1516 A); a `+` cell adds;
/// nothing for anything else.
fn opened(arrange: &UiArrangeDescription, place: &Focus) -> UiPageMove {
    match place {
        Focus::Corner => UiPageMove::Act(place.clone(), Command::SongSettings),
        &Focus::TrackHeader { track, half } => UiPageMove::Open(PageAddress::Track { track, half }),
        &Focus::SceneHeader(scene) => UiPageMove::Open(PageAddress::Scene { scene }),
        &Focus::Clip { track, scene } if arrange.clip_at(track, scene).is_some() => {
            UiPageMove::Open(PageAddress::Clip { track, scene })
        }
        Focus::Clip { .. } => UiPageMove::Act(place.clone(), Command::AddClip),
        _ => adding(place).unwrap_or(UiPageMove::Nothing),
    }
}

/// What an input does on Arrange, with the cursor on a place: the arrows move the cursor, ENTER or a double-click opens
/// the set's page on its Song tab (from the corner), a track's, a scene's or a clip's, a click puts the cursor on what was clicked,
/// and one click on the corner's gear or a `+` cell does what ENTER does there.
pub fn perform_on_arrange(
    arrange: &UiArrangeDescription,
    current: Option<&Focus>,
    input: &UiPageInput,
) -> UiPageMove {
    match (input, current) {
        (UiPageInput::Key(Key::Enter), Some(current)) => opened(arrange, current),
        (UiPageInput::Key(key), Some(current)) => arrange_step(arrange, current, *key),
        (UiPageInput::Click(place, _), _) if place.is_drop_only() => UiPageMove::Nothing,
        (UiPageInput::Click(place, _), _) if is_button_cell(place) => opened(arrange, place),
        (UiPageInput::Click(place, UiClickCount::Double), _) => opened(arrange, place),
        (UiPageInput::Click(place, UiClickCount::Single), _) => UiPageMove::Cursor(place.clone()),
        _ => UiPageMove::Nothing,
    }
}

/// The place Up or Down moves the cursor to along a page's places in their order; nothing at either end.
pub fn step_along(places: &[Focus], current: Option<&Focus>, key: Key) -> UiPageMove {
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
    let (targets, rows): (Vec<UiTargetId>, Vec<Focus>) = list.places().into_iter().unzip();
    let at = list.cursor.and_then(|cursor| targets.iter().position(|target| *target == cursor));
    match at.and_then(|at| rows.get(at)) {
        None if key == Key::Down => {
            rows.into_iter().next().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        current => step_along(&rows, current, key),
    }
}

/// A details page's places Up and Down move over: the tab shown, then its list's rows or its fields.
pub fn details_stops(details: &UiDetailsDescription) -> Vec<Focus> {
    let chosen: Vec<Focus> = details
        .tabs
        .labels
        .iter()
        .filter(|label| label.is_chosen)
        .filter_map(|label| Some(Focus::Tab(label.name?)))
        .collect();
    let places = details.places().into_iter().map(|(_, place)| place);
    places.filter(|place| !matches!(place, Focus::Tab(_)) || chosen.contains(place)).collect()
}

/// The cursor on the tab shown, where Up from a field with nothing above it goes.
pub fn tab_shown(details: &UiDetailsDescription) -> UiPageMove {
    let mut tabs =
        details_stops(details).into_iter().filter(|place| matches!(place, Focus::Tab(_)));
    tabs.next_back().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
}

/// The picker a named choice field opens, on its choices; none for a field of another kind or whose choices are not
/// known.
pub fn picked(details: &UiDetailsDescription, name: &FieldId) -> Option<UiPageMove> {
    let UiFieldControl::Choice { choices: Some(choices) } = &details.field(name)?.control else {
        return None;
    };
    Some(UiPageMove::Pick(name.clone(), choices.clone()))
}

/// What a row of a page's list does when pressed: the row that adds one adds there, a row of a clip's list of
/// patterns opens its pattern, and any other row opens what it lists; nothing for any other place.
pub fn opened_from_list(details: &UiDetailsDescription, place: &Focus) -> UiPageMove {
    let name = match place {
        Focus::NewItem => return adding_row(details),
        Focus::Row(row) => row.name(),
        _ => return UiPageMove::Nothing,
    };
    let is_patterns = details.chosen_tab().is_some_and(|tab| tab.name == Some(PATTERNS));
    if !details.places().into_iter().any(|(_, listed)| listed == *place) {
        UiPageMove::Nothing
    } else if is_patterns {
        UiPageMove::Open(PageAddress::pattern(name))
    } else {
        UiPageMove::OpenRow(place.clone())
    }
}

/// The row that adds to the page's list, where it has one, which A presses from anywhere on the page.
pub fn adding_row(details: &UiDetailsDescription) -> UiPageMove {
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    if rows.any(|row| row.is_new_item) {
        UiPageMove::AddRow
    } else {
        UiPageMove::Nothing
    }
}

/// `Bksp` on a row of the page's list that names an item: the item taken out of the list; nothing on the row that adds
/// one.
pub fn removed_from_list(details: &UiDetailsDescription, place: &Focus) -> UiPageMove {
    let is_listed = details.places().into_iter().any(|(_, listed)| listed == *place);
    match place {
        Focus::Row(_) if is_listed => UiPageMove::RemoveRow(place.clone()),
        _ => UiPageMove::Nothing,
    }
}

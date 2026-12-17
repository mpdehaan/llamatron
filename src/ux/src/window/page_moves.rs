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
use crate::window::UiPageInput;

/// What a move on a page asks of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPageMove {
    Nothing,
    /// The cursor goes to a place.
    Cursor(Focus),
    /// A page opens over the others.
    Open(PageAddress),
    /// Another tab is shown, the cursor where its description puts it.
    TabShown,
    /// The cursor goes to a choice field, whose picker opens on its choices.
    Pick(FieldId),
    /// The cursor goes to a place whose action, by its title, is not built yet, which the status says.
    NotBuilt(Focus, String),
    /// The cursor goes to a field, which an input changes.
    Edit(FieldId, UiFieldInput),
    /// The cursor goes to a place, and the action of it is done there, such as a `+` cell's adding.
    Act(Focus, Command),
    /// The cursor goes to the row that adds to the page's list, which adds there, as a More Generators tab's does.
    AddRow(Focus),
    /// The cursor goes to a row of the page's list, which opens what it lists, as a generator on More Generators.
    OpenRow(Focus),
    /// The cursor stays on a row of the page's list, which is taken out of it.
    RemoveRow(Focus),
}

/// The place an arrow key moves the cursor to over Arrange's grid: Left and Right go on past the `+` columns' empty
/// cells to the next place on the row; Up and Down go to the place in the same column; nothing at an edge or where
/// the column holds no place.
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

/// The page the corner (the set's page on its Song tab, the song's settings), a track's header,
/// a scene's header or a clip's cell opens; an empty cell asks the pattern of a clip there (1516 A); a `+` cell adds;
/// nothing for anything else.
fn opened(arrange: &UiArrangeDescription, place: &Focus) -> UiPageMove {
    match place {
        Focus::Corner => UiPageMove::Act(place.clone(), Command::SongSettings),
        &Focus::TrackHeader(track) => UiPageMove::Open(PageAddress::Track { track }),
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
    let rows: Vec<Focus> = list.places().into_iter().map(|(_, place)| place).collect();
    match list.cursor_place() {
        None if key == Key::Down => {
            rows.into_iter().next().map_or(UiPageMove::Nothing, UiPageMove::Cursor)
        }
        current => step_along(&rows, current.as_ref(), key),
    }
}

/// A details page's places Up and Down move over: the side shown, its row of sides one place above its tabs; the tab
/// shown; then its list's rows or its fields.
pub fn details_stops(details: &UiDetailsDescription) -> Vec<Focus> {
    let labels = details.sides.labels.iter().chain(&details.tabs.labels);
    let chosen: Vec<Focus> = labels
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
    field_choices(details, name)?;
    Some(UiPageMove::Pick(name.clone()))
}

/// The choices of a named choice field, as its picker lists them; none for a field of another kind or whose choices
/// are not known.
pub fn field_choices<'a>(
    details: &'a UiDetailsDescription,
    name: &FieldId,
) -> Option<&'a FieldPicker> {
    match &details.field(name)?.control {
        UiFieldControl::Choice { choices: Some(choices) } => Some(choices),
        _ => None,
    }
}

/// What a row of a page's list does when pressed: the row that adds one adds there, a row of a clip's list of
/// patterns opens its pattern, and any other row opens what it lists; nothing for any other place.
pub fn opened_from_list(details: &UiDetailsDescription, place: &Focus) -> UiPageMove {
    let Focus::Row(name) = place else {
        return UiPageMove::Nothing;
    };
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    let is_patterns = details.chosen_tab().is_some_and(|tab| tab.name == Some(PATTERNS));
    match rows.find(|row| row.name() == name) {
        Some(row) if row.is_new_item => UiPageMove::AddRow(place.clone()),
        Some(_) if is_patterns => UiPageMove::Open(PageAddress::pattern(name)),
        Some(_) => UiPageMove::OpenRow(place.clone()),
        None => UiPageMove::Nothing,
    }
}

/// The row that adds to the page's list, where it has one, which A presses from anywhere on the page.
pub fn adding_row(details: &UiDetailsDescription) -> UiPageMove {
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    let row = rows.find(|row| row.is_new_item).map(|row| Focus::Row(row.name().to_string()));
    row.map_or(UiPageMove::Nothing, UiPageMove::AddRow)
}

/// `Bksp` on a row of the page's list that names an item: the item taken out of the list; nothing on the row that adds
/// one.
pub fn removed_from_list(details: &UiDetailsDescription, place: &Focus) -> UiPageMove {
    let Focus::Row(name) = place else {
        return UiPageMove::Nothing;
    };
    let mut rows = details.list.iter().flat_map(|list| &list.rows);
    match rows.find(|row| row.name() == name) {
        Some(row) if !row.is_new_item => UiPageMove::RemoveRow(place.clone()),
        _ => UiPageMove::Nothing,
    }
}

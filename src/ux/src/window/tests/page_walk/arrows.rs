// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrows from every field of a tab: Up and Down a field of the next line of its own column where there is one,
//! from a line's one field the first of a line of two; Left and Right the other field of its own line that way, else
//! the nearest field on the same line of another column, where a column that way has one there (an effect's choice standing
//! above its settings' heading reaches the next effect's choice), else a field of the column beside in its band, a row
//! of the band's list left of its first column where it has one, as a clip's patterns, or the field itself past the
//! band's first or last column; into the names of a tab's items, always the item shown. No place stands for two targets.

use std::collections::VecDeque;

use llamatron_drawing::PICKED_MARK;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;

use super::UiPageWalk;
use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiFieldDescription,
};
use crate::description::page::UiPageDescription;
use crate::window::input::UiClickCount;

/// The keys pressed from every field.
const ARROWS: [Key; 4] = [Key::Left, Key::Right, Key::Down, Key::Up];

/// An arrow pressed from a field.
type UiArrowMove = (Focus, Key);

/// The groups of fields of the page shown; none on a page of no fields.
fn groups(walk: &UiPageWalk) -> Vec<UiColumnGroupDescription> {
    match &*walk.window.describe_page() {
        UiPageDescription::Details(page) => page.groups.clone(),
        _ => Vec::new(),
    }
}

/// Every arrow from every field of the groups shown.
fn moves(groups: &[UiColumnGroupDescription]) -> Vec<UiArrowMove> {
    let columns = groups.iter().flat_map(|group| &group.columns);
    let fields = columns.flat_map(|column| &column.fields).flat_map(UiFieldDescription::on_line);
    let fields = fields.filter_map(field_place);
    fields.flat_map(|from| ARROWS.map(|key| (from.clone(), key))).collect()
}

/// The place of a field.
fn field_place(field: &UiFieldDescription) -> Option<Focus> {
    field.id().cloned().map(Focus::Field)
}

/// The places an arrow from a field may land on, as the groups shown place the field; none where they show no such
/// field.
fn landings(groups: &[UiColumnGroupDescription], (from, key): &UiArrowMove) -> Vec<Focus> {
    let landings =
        groups.iter().find_map(|group| group_landings(group, from, *key)).unwrap_or_default();
    let is_entering = !is_in_items(from) && landings.iter().any(is_in_items);
    match item_shown(groups).filter(|_| is_entering) {
        Some(shown) => vec![shown],
        None => landings,
    }
}

/// Whether a place is the name of one of a tab's items.
fn is_item(place: &Focus) -> bool {
    matches!(place, Focus::Field(FieldId::Item(_)))
}

/// Whether a place is in the list of a tab's items: the name of one, or the row that adds one.
fn is_in_items(place: &Focus) -> bool {
    is_item(place) || is_adding_row(place)
}

/// Whether a place is the row that adds an item, which a click presses.
fn is_adding_row(place: &Focus) -> bool {
    matches!(place, Focus::Field(FieldId::NewItem))
}

/// The name of the tab's item shown, the one marked; none on a tab that lists no items.
fn item_shown(groups: &[UiColumnGroupDescription]) -> Option<Focus> {
    let fields = groups.iter().flat_map(|group| &group.columns).flat_map(|column| &column.fields);
    let is_marked =
        |field: &&UiFieldDescription| field.value_text.ends_with(PICKED_MARK.trim_end());
    let mut names = fields.filter(is_marked).filter_map(field_place);
    names.find(is_item)
}

/// The places an arrow from a field of a group may land on; none where the group does not hold the field.
fn group_landings(group: &UiColumnGroupDescription, from: &Focus, key: Key) -> Option<Vec<Focus>> {
    let columns = &group.columns;
    let place =
        |column: &UiColumnDescription, row: usize| column.fields.get(row).and_then(field_place);
    let (at, row) = columns.iter().enumerate().find_map(|(at, column)| {
        let row = (0..column.fields.len()).find(|row| line_places(column, *row).contains(from))?;
        Some((at, row))
    })?;
    if let Some(landing) = other_on_line(&columns[at], row, (from, key)) {
        return Some(vec![landing]);
    }
    let column = &columns[at];
    let line = column.line_of(row);
    let on_line = |each: &UiColumnDescription| {
        let found = (0..each.fields.len()).find(|row| each.line_of(*row) == line);
        found.and_then(|row| place(each, row)).map(|landing| vec![landing])
    };
    let every = |each: &UiColumnDescription| {
        (0..each.fields.len()).filter_map(|row| place(each, row)).collect()
    };
    let listed = || group.list.iter().flat_map(|list| list.places()).map(|(_, row)| row).collect();
    let beside = |by: Option<usize>| match by.and_then(|by| columns.get(by)) {
        Some(each) => every(each),
        None if by.is_none() && group.list.is_some() => listed(),
        None => vec![from.clone()],
    };
    Some(match key {
        Key::Left => columns[..at]
            .iter()
            .rev()
            .find_map(on_line)
            .unwrap_or_else(|| beside(at.checked_sub(1))),
        Key::Right => {
            columns[at + 1..].iter().find_map(on_line).unwrap_or_else(|| beside(Some(at + 1)))
        }
        Key::Down => next_line_landings(column, row, Some(row + 1), from),
        _ => next_line_landings(column, row, row.checked_sub(1), from),
    })
}

/// The places of a line of a column, one or two; none past its last.
fn line_places(column: &UiColumnDescription, row: usize) -> Vec<Focus> {
    let fields = column.fields.get(row).into_iter().flat_map(UiFieldDescription::on_line);
    fields.filter_map(field_place).collect()
}

/// The other field of a line that Left or Right reaches; none where the line has none that way.
fn other_on_line(
    column: &UiColumnDescription,
    row: usize,
    (from, key): (&Focus, Key),
) -> Option<Focus> {
    let places = line_places(column, row);
    let at = places.iter().position(|place| place == from)?;
    let to = match key {
        Key::Left => at.checked_sub(1)?,
        Key::Right => at + 1,
        _ => return None,
    };
    places.get(to).cloned()
}

/// The field of the line above or below an arrow reaches: the one at the same place in its line, else the line's first;
/// none where the column has no such line.
fn next_line_landings(
    column: &UiColumnDescription,
    row: usize,
    to: Option<usize>,
    from: &Focus,
) -> Vec<Focus> {
    let at = line_places(column, row).iter().position(|place| place == from).unwrap_or(0);
    let places = to.map(|to| line_places(column, to)).unwrap_or_default();
    places.get(at).or_else(|| places.first()).cloned().into_iter().collect()
}

/// Every arrow from every field of the tab, each made once, read from the page as it shows when made, since the cursor
/// on a kit's voice's name shows that voice's settings beside.
pub(super) fn walk(walk: &mut UiPageWalk, _: &PageAddress) {
    repeated_place_problems(walk);
    let mut shown = groups(walk);
    let mut pending: VecDeque<UiArrowMove> = moves(&shown).into();
    let mut made: Vec<UiArrowMove> = Vec::new();
    while let Some(arrow) = pending.pop_front() {
        if made.contains(&arrow) {
            continue;
        }
        made.push(arrow.clone());
        let (from, key) = &arrow;
        let is_shown = match is_adding_row(from) {
            true => walk.stand_on(from),
            false => walk.click_place(from, UiClickCount::Single),
        };
        // A click on a choice field opens its picker too, which ESC closes, the cursor staying on the field.
        walk.close_subwindow();
        let now = groups(walk);
        if now != shown {
            pending.extend(moves(&now));
            shown = now;
        }
        let to = landings(&shown, &arrow);
        // An arrow from a field with none below or above it leaves the fields, which the tours hold.
        if to.is_empty() {
            continue;
        }
        walk.hold(*key);
        let landed = walk.cursor();
        if !is_shown || !landed.as_ref().is_some_and(|landed| to.contains(landed)) {
            walk.problem(&format!("{key:?} from {from:?} lands on {landed:?}, not {to:?}"));
        }
    }
}

/// A place the tab stands for more than once, which no cursor can tell apart.
fn repeated_place_problems(walk: &mut UiPageWalk) {
    let places: Vec<Focus> =
        walk.window.describe_page().places().into_iter().map(|(_, place)| place).collect();
    for (at, place) in places.iter().enumerate() {
        if places[..at].contains(place) {
            walk.problem(&format!("{place:?} stands for more than one target"));
        }
    }
}

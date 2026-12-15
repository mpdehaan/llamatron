// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrows from every field of a tab: Up and Down the next field of its own column where there is one; Left and
//! Right the nearest field on its own line that way, where a column that way has one there (an effect's choice standing
//! above its settings' heading reaches the next effect's choice), else a field of the column beside in its band, or the
//! field itself past the band's first or last column. No place stands for two targets.

use std::collections::{HashSet, VecDeque};

use llamatron_session::input::key::Key;

use super::UiPageWalk;
use crate::description::details::{UiColumnDescription, UiColumnGroupDescription};
use crate::description::page::UiPageDescription;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;

/// The keys pressed from every field.
const ARROWS: [Key; 4] = [Key::Left, Key::Right, Key::Down, Key::Up];

/// An arrow pressed from a field.
type UiArrowMove = (UiCursorPlace, Key);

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
    let fields = columns.flat_map(|column| {
        column.fields.iter().map(|field| UiCursorPlace::Field(column.name_of(field)))
    });
    fields.flat_map(|from| ARROWS.map(|key| (from.clone(), key))).collect()
}

/// The places an arrow from a field may land on, as the groups shown place the field; none where they show no such
/// field.
fn landings(groups: &[UiColumnGroupDescription], (from, key): &UiArrowMove) -> Vec<UiCursorPlace> {
    groups.iter().find_map(|group| group_landings(group, from, *key)).unwrap_or_default()
}

/// The places an arrow from a field of a group may land on; none where the group does not hold the field.
fn group_landings(
    group: &UiColumnGroupDescription,
    from: &UiCursorPlace,
    key: Key,
) -> Option<Vec<UiCursorPlace>> {
    let columns = &group.columns;
    let place = |column: &UiColumnDescription, row: usize| {
        UiCursorPlace::Field(column.name_of(&column.fields[row]))
    };
    let (at, row) = columns.iter().enumerate().find_map(|(at, column)| {
        let row = (0..column.fields.len()).find(|row| place(column, *row) == *from)?;
        Some((at, row))
    })?;
    let column = &columns[at];
    let line = column.line_of(row);
    let on_line = |each: &UiColumnDescription| {
        let found = (0..each.fields.len()).find(|row| each.line_of(*row) == line);
        found.map(|row| vec![place(each, row)])
    };
    let every =
        |each: &UiColumnDescription| (0..each.fields.len()).map(|row| place(each, row)).collect();
    let beside = |by: Option<usize>| {
        by.and_then(|by| columns.get(by)).map_or_else(|| vec![from.clone()], every)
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
        Key::Down => vec![if row + 1 < column.fields.len() {
            place(column, row + 1)
        } else {
            return Some(Vec::new());
        }],
        _ => match row.checked_sub(1) {
            Some(above) => vec![place(column, above)],
            None => return Some(Vec::new()),
        },
    })
}

/// Every arrow from every field of the tab, each made once, read from the page as it shows when made, since the cursor
/// on a kit's voice's name shows that voice's settings beside.
pub(super) fn walk(walk: &mut UiPageWalk, _: &UiPageAddress) {
    repeated_place_problems(walk);
    let mut shown = groups(walk);
    let mut pending: VecDeque<UiArrowMove> = moves(&shown).into();
    let mut made = HashSet::new();
    while let Some(arrow) = pending.pop_front() {
        if !made.insert(arrow.clone()) {
            continue;
        }
        let (from, key) = &arrow;
        let is_shown = walk.click_place(from, UiClickCount::Single);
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
    let places: Vec<UiCursorPlace> =
        walk.window.describe_page().places().into_iter().map(|(_, place)| place).collect();
    let mut once = HashSet::new();
    for place in places {
        if !once.insert(place.clone()) {
            walk.problem(&format!("{place:?} stands for more than one target"));
        }
    }
}

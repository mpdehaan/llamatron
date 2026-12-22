// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrows from every field of a tab: Up and Down the next field of its own column where there is one; Left and
//! Right the nearest field on its own line that way, where a column that way has one there (an effect's choice standing
//! above its settings' heading reaches the next effect's choice), else a field of the column beside in its band, a row
//! of the band's list left of its first column where it has one, as a clip's patterns, or the field itself past the
//! band's first or last column. No place stands for two targets.

use std::collections::VecDeque;

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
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
    let fields = columns.flat_map(|column| &column.fields).filter_map(field_place);
    fields.flat_map(|from| ARROWS.map(|key| (from.clone(), key))).collect()
}

/// The place of a field.
fn field_place(field: &UiFieldDescription) -> Option<Focus> {
    field.id().cloned().map(Focus::Field)
}

/// The places an arrow from a field may land on, as the groups shown place the field; none where they show no such
/// field.
fn landings(groups: &[UiColumnGroupDescription], (from, key): &UiArrowMove) -> Vec<Focus> {
    groups.iter().find_map(|group| group_landings(group, from, *key)).unwrap_or_default()
}

/// The places an arrow from a field of a group may land on; none where the group does not hold the field.
fn group_landings(group: &UiColumnGroupDescription, from: &Focus, key: Key) -> Option<Vec<Focus>> {
    let columns = &group.columns;
    let place =
        |column: &UiColumnDescription, row: usize| column.fields.get(row).and_then(field_place);
    let (at, row) = columns.iter().enumerate().find_map(|(at, column)| {
        let row =
            (0..column.fields.len()).find(|row| place(column, *row).as_ref() == Some(from))?;
        Some((at, row))
    })?;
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
        Key::Down => place(column, row + 1).into_iter().collect(),
        _ => row.checked_sub(1).and_then(|above| place(column, above)).into_iter().collect(),
    })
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
    let places: Vec<Focus> =
        walk.window.describe_page().places().into_iter().map(|(_, place)| place).collect();
    for (at, place) in places.iter().enumerate() {
        if places[..at].contains(place) {
            walk.problem(&format!("{place:?} stands for more than one target"));
        }
    }
}

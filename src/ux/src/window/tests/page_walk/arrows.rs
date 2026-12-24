// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrows from every field of a tab: Up and Down a field of the next line of its own column where there is one,
//! from a line's one field the first of a line of two; Left and Right the other field of its own line that way, else
//! the nearest field on the same line of another column, where a column that way has one there (an effect's choice standing
//! above its settings' heading reaches the next effect's choice), else a field of the column beside in its band, boxes
//! one under another counting as one place and only a box's own columns beside each other in it, a row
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

/// A column where its group shows it: the place of its stack of boxes in the group, of its box in the stack and of
/// itself in the box, and the line its box starts on.
#[derive(Clone, Copy)]
struct UiStackedColumn<'a> {
    column: &'a UiColumnDescription,
    stack: usize,
    box_at: usize,
    at: usize,
    top: u32,
}

impl UiStackedColumn<'_> {
    /// The place of one of its rows' first field.
    fn place(&self, row: usize) -> Option<Focus> {
        self.column.fields.get(row).and_then(field_place)
    }

    /// The places of every row's first field.
    fn places(&self) -> impl Iterator<Item = Focus> + '_ {
        (0..self.column.fields.len()).filter_map(|row| self.place(row))
    }

    /// The place of the field on a line of the group.
    fn place_on(&self, line: u32) -> Option<Focus> {
        let row = (0..self.column.fields.len()).find(|row| self.line_of(*row) == line)?;
        self.place(row)
    }

    fn line_of(&self, row: usize) -> u32 {
        self.top + self.column.line_of(row)
    }

    /// Whether Left or Right goes from another column to it: a column of the same box, or one of a stack that way.
    fn is_toward(&self, from: &UiStackedColumn<'_>, key: Key) -> bool {
        let is_in_box = self.stack == from.stack && self.box_at == from.box_at;
        let (own, other) = if is_in_box { (self.at, from.at) } else { (self.stack, from.stack) };
        if key == Key::Left {
            own < other
        } else {
            own > other
        }
    }
}

/// The columns of a group where the group shows them.
fn placed_columns(group: &UiColumnGroupDescription) -> Vec<UiStackedColumn<'_>> {
    let mut placed = Vec::new();
    for (stack, boxes) in group.stacks().into_iter().enumerate() {
        let mut top = 0;
        for (box_at, columns) in boxes.into_iter().enumerate() {
            let lines = columns.iter().map(|column| column.lines()).max().unwrap_or(0);
            for (at, column) in columns.into_iter().enumerate() {
                placed.push(UiStackedColumn { column, stack, box_at, at, top });
            }
            top += lines;
        }
    }
    placed
}

/// The places an arrow from a field of a group may land on; none where the group does not have the field.
fn group_landings(group: &UiColumnGroupDescription, from: &Focus, key: Key) -> Option<Vec<Focus>> {
    let columns = placed_columns(group);
    let (own, row) = columns.iter().find_map(|own| {
        let rows = 0..own.column.fields.len();
        let row = rows.into_iter().find(|row| line_places(own.column, *row).contains(from))?;
        Some((own, row))
    })?;
    if let Some(landing) = other_on_line(own.column, row, (from, key)) {
        return Some(vec![landing]);
    }
    Some(match key {
        Key::Left | Key::Right => {
            across_landings(group, &columns, (own, row), key).unwrap_or_else(|| vec![from.clone()])
        }
        Key::Down => next_line_landings(own.column, row, Some(row + 1), from),
        _ => next_line_landings(own.column, row, row.checked_sub(1), from),
    })
}

/// The places Left or Right from a row of a column may land on: the nearest on its line, else any of the column or the
/// stack beside it, else a row of the group's list left of them all; none where nothing is that way.
fn across_landings(
    group: &UiColumnGroupDescription,
    columns: &[UiStackedColumn<'_>],
    (own, row): (&UiStackedColumn<'_>, usize),
    key: Key,
) -> Option<Vec<Focus>> {
    let mut toward: Vec<_> = columns.iter().filter(|each| each.is_toward(own, key)).collect();
    toward.sort_by_key(|each| (each.stack, each.at));
    if key == Key::Left {
        toward.reverse();
    }
    let line = own.line_of(row);
    if let Some(landing) = toward.iter().find_map(|each| each.place_on(line)) {
        return Some(vec![landing]);
    }
    let Some(nearest) = toward.first() else {
        let list = group.list.as_ref().filter(|_| key == Key::Left)?;
        return Some(list.places().into_iter().map(|(_, row)| row).collect());
    };
    let is_beside = |each: &&&UiStackedColumn<'_>| match nearest.stack == own.stack {
        true => each.at == nearest.at,
        false => each.stack == nearest.stack,
    };
    Some(toward.iter().filter(is_beside).flat_map(|each| each.places()).collect())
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

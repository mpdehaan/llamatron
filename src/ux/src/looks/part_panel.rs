// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panel under a page's tiles: the settings of the chosen part in columns side by side, its groups one after another
//! down them, and the panel's top line with the name of each group.

use llamatron_model::pages::page::PanelHeight;
use llamatron_model::pages::page_tab::PageTab;

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiFieldDescription, UiPanelGroup, UiPartPanel, UiTabRow,
    HEADING_ABOVE_LINES,
};
use crate::looks::details::{tiled_column_of, HEADING_LINES};
use crate::looks::part_tabs::names_of_part;
use crate::window::targets::UiTargetId;

/// The lines a column of the panel has the room for, its heading among them.
const LINES_DOWN: u32 = 9;
/// The fewest rows of a long group that a column has under the group's heading.
const FEWEST_ROWS: u32 = 2;

/// Settings of a part that belong together, under their heading; the part's own first ones have none, since the panel's
/// top line names the part.
struct UiSettingsGroup {
    heading: Option<String>,
    fields: Vec<UiFieldDescription>,
}

/// A column of the panel as it fills from its top.
#[derive(Default)]
struct UiPanelColumn {
    heading: Option<String>,
    fields: Vec<UiFieldDescription>,
}

/// The columns of a panel, filled one after another: a group is whole in one column where it is no longer than one, and
/// a longer one goes on from column to column.
pub(super) fn panel_columns(columns: Vec<UiColumnDescription>) -> Vec<UiColumnDescription> {
    let mut filled: Vec<UiPanelColumn> = Vec::new();
    for group in columns.into_iter().flat_map(groups_of) {
        place_group(&mut filled, group);
    }
    filled.into_iter().map(UiPanelColumn::into_description).collect()
}

/// The columns of settings that a tile shows in place of pictures, side by side as their tab places them, under no
/// heading, since the tile has its title.
pub(super) fn tile_columns(columns: Vec<UiColumnDescription>) -> Vec<UiColumnDescription> {
    let untitled =
        |column: UiColumnDescription| tiled_column_of(None, column.fields, UiColumnFrame::Unboxed);
    columns.into_iter().map(untitled).collect()
}

/// The panel of a tab with a tile, by the tabs of its page and its columns, a target for each name of a group; none for a
/// tab with no tile, or whose tile shows its settings.
pub(super) fn panel_of(
    (tab, tabs): (&PageTab, &UiTabRow),
    columns: &[&UiColumnDescription],
    height: PanelHeight,
    next_target: impl FnMut() -> UiTargetId,
) -> Option<UiPartPanel> {
    let tile = tab.tile.as_ref().filter(|tile| !tile.has_settings)?;
    let has_several_tabs = tab.label_in_part.is_some();
    // The first settings of one of a part's several tabs have a heading, and are named by it as the others are.
    let first_name = (!has_several_tabs).then(|| tab.shown_title());
    Some(UiPartPanel {
        title: tab.shown_title(),
        detail: tile.panel_detail.clone().unwrap_or_else(|| tile.detail.clone()),
        tabs: has_several_tabs.then(|| names_of_part(tab, &tabs.labels)),
        groups: named_groups(first_name, columns, next_target),
        height,
    })
}

/// The name given is that of the first settings where they have no heading of their own.
fn named_groups(
    mut first_name: Option<String>,
    columns: &[&UiColumnDescription],
    mut next_target: impl FnMut() -> UiTargetId,
) -> Vec<UiPanelGroup> {
    let mut groups: Vec<UiPanelGroup> = Vec::new();
    for column in columns {
        for (at, field) in column.fields.iter().enumerate() {
            let heading = if at == 0 { &column.heading } else { &field.heading_above };
            let first_name = first_name.take();
            if let Some(name) = heading.clone().or(first_name) {
                let switch = column.switch.iter().filter(|_| at == 0);
                let mut from_heading = switch.chain(&column.fields[at..]);
                let first = from_heading.find(|each| !each.has_no_effect).unwrap_or(field);
                groups.push(UiPanelGroup { name, target: next_target(), first: first.target });
            }
        }
    }
    groups
}

/// A column's groups: its own, and one from each heading over a field of it.
fn groups_of(column: UiColumnDescription) -> Vec<UiSettingsGroup> {
    let UiColumnDescription { heading, fields, .. } = column;
    let mut groups = Vec::new();
    let mut group = UiSettingsGroup { heading, fields: Vec::new() };
    for mut field in fields {
        if let Some(heading) = field.heading_above.take() {
            let next = UiSettingsGroup { heading: Some(heading), fields: Vec::new() };
            groups.push(std::mem::replace(&mut group, next));
        }
        group.fields.push(field);
    }
    groups.push(group);
    groups.retain(|group| !group.fields.is_empty());
    groups
}

/// The lines that some fields take.
fn lines_of(fields: &[UiFieldDescription]) -> u32 {
    fields.iter().map(UiFieldDescription::lines).sum()
}

impl UiSettingsGroup {
    /// Whether the group has more lines than a column.
    fn is_longer_than_a_column(&self) -> bool {
        HEADING_LINES + lines_of(&self.fields) > LINES_DOWN
    }

    /// Whether the group starts under what a column has already: whole, or where it is longer than a column its first
    /// rows.
    fn fits_under(&self, column: &UiPanelColumn) -> bool {
        let rows =
            if self.is_longer_than_a_column() { FEWEST_ROWS } else { lines_of(&self.fields) };
        column.lines() + HEADING_ABOVE_LINES + rows <= LINES_DOWN
    }
}

impl UiPanelColumn {
    fn lines(&self) -> u32 {
        self.heading.as_ref().map_or(0, |_| HEADING_LINES) + lines_of(&self.fields)
    }

    fn into_description(self) -> UiColumnDescription {
        tiled_column_of(self.heading.as_deref(), self.fields, UiColumnFrame::Unboxed)
    }
}

/// Places a group after those before it: under them where it fits there, else from the top of the next column, and in the
/// columns after that as far as it is longer.
fn place_group(columns: &mut Vec<UiPanelColumn>, mut group: UiSettingsGroup) {
    let is_under = columns.last().is_some_and(|last| group.fits_under(last));
    let heading = group.heading.take();
    if is_under {
        if let Some(first) = group.fields.first_mut() {
            first.heading_above = heading;
        }
    } else {
        columns.push(UiPanelColumn { heading, fields: Vec::new() });
    }
    for field in group.fields {
        match columns.last_mut() {
            Some(last) if last.lines() + field.lines() <= LINES_DOWN => last.fields.push(field),
            _ => columns.push(UiPanelColumn { heading: None, fields: vec![field] }),
        }
    }
}

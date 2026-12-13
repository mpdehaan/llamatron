// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides where the arrows move the cursor inside a tab box (SP3 in UX_DRAWING.md).

use crate::keys::stepping::StepWay;

pub(super) const TOP_BAND: i64 = -1;
const FIRST_COLUMN: i64 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TabPosition {
    pub(crate) band: i64,
    pub(crate) column: i64,
    pub(crate) line: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxMove {
    Field(usize),
    Tabs,
    Below,
}

pub(crate) struct TabCursorMap {
    positions: Vec<TabPosition>,
}

impl TabCursorMap {
    pub(crate) fn new(positions: Vec<TabPosition>) -> TabCursorMap {
        TabCursorMap { positions }
    }

    pub(crate) fn position(&self, index: usize) -> TabPosition {
        self.positions[index]
    }

    pub(crate) fn below(&self, index: usize) -> BoxMove {
        let position = self.positions[index];
        let column = self.column_fields(position.band, position.column);
        if let Some(next) = column.into_iter().find(|field| *field > index) {
            return BoxMove::Field(next);
        }
        let Some(band) = self.bands().into_iter().find(|band| *band > position.band) else {
            return BoxMove::Below;
        };
        let nearest = self.nearest_column(band, position.column);
        BoxMove::Field(self.column_fields(band, nearest)[0])
    }

    pub(crate) fn above(&self, index: usize) -> BoxMove {
        let position = self.positions[index];
        let column = self.column_fields(position.band, position.column);
        if let Some(previous) = column.into_iter().rfind(|field| *field < index) {
            return BoxMove::Field(previous);
        }
        let Some(band) = self.bands().into_iter().rfind(|band| *band < position.band) else {
            return BoxMove::Tabs;
        };
        let nearest = self.nearest_column(band, position.column);
        self.column_fields(band, nearest)
            .last()
            .map_or(BoxMove::Tabs, |field| BoxMove::Field(*field))
    }

    pub(crate) fn beside(&self, index: usize, step: StepWay) -> usize {
        let position = self.positions[index];
        let fields = self.column_fields(position.band, position.column + step.offset());
        self.nearest(fields, position.line).unwrap_or(index)
    }

    /// The first field of the column after a field's, as ENTER on a tree's node goes to the top of its panel; the
    /// field itself where no column follows.
    pub(crate) fn head_of_next_column(&self, index: usize) -> usize {
        let position = self.positions[index];
        let next = self.column_fields(position.band, position.column + 1);
        next.first().copied().unwrap_or(index)
    }

    pub(crate) fn closest_field(&self, position: TabPosition) -> usize {
        let mut bands = self.bands();
        bands.sort_by_key(|band| (band - position.band).abs());
        for band in bands {
            let same = self.column_fields(band, position.column);
            if let Some(found) = self.nearest(same, position.line) {
                return found;
            }
        }
        0
    }

    pub(crate) fn has_columns_beside(&self, index: usize) -> bool {
        let position = self.positions[index];
        self.positions
            .iter()
            .any(|other| other.band == position.band && other.column != position.column)
    }

    pub(crate) fn entry_from_below(&self) -> Option<usize> {
        let band = *self.bands().last()?;
        self.column_fields(band, FIRST_COLUMN).last().copied()
    }

    fn column_fields(&self, band: i64, column: i64) -> Vec<usize> {
        (0..self.positions.len())
            .filter(|field| {
                self.positions[*field].band == band && self.positions[*field].column == column
            })
            .collect()
    }

    fn bands(&self) -> Vec<i64> {
        let mut bands: Vec<i64> = self.positions.iter().map(|position| position.band).collect();
        bands.sort_unstable();
        bands.dedup();
        bands
    }

    fn nearest_column(&self, band: i64, column: i64) -> i64 {
        let mut columns: Vec<i64> = self
            .positions
            .iter()
            .filter(|position| position.band == band)
            .map(|position| position.column)
            .collect();
        columns.sort_unstable();
        columns.dedup();
        if columns.contains(&column) {
            column
        } else {
            *columns.last().unwrap_or(&FIRST_COLUMN)
        }
    }

    fn nearest(&self, fields: Vec<usize>, line: i64) -> Option<usize> {
        fields.into_iter().min_by_key(|field| {
            let position = self.positions[*field];
            ((position.line - line).abs(), position.line)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_columns() -> TabCursorMap {
        let band = 0;
        let at = |column, line| TabPosition { band, column, line };
        let (first, second) = (0, 1);
        let (top, middle, bottom) = (0, 1, 2);
        TabCursorMap::new(vec![
            at(first, top),
            at(first, middle),
            at(first, bottom),
            at(second, top),
            at(second, middle),
        ])
    }

    #[test]
    fn up_and_down_keep_to_a_column_and_leave_at_its_ends() {
        let layout = two_columns();
        let (head, middle, foot) = (0, 1, 2);
        assert_eq!(layout.below(head), BoxMove::Field(middle));
        assert_eq!(layout.below(foot), BoxMove::Below);
        assert_eq!(layout.above(middle), BoxMove::Field(head));
        assert_eq!(layout.above(head), BoxMove::Tabs);
        let second_head = 3;
        assert_eq!(layout.above(second_head), BoxMove::Tabs);
    }

    #[test]
    fn left_and_right_go_to_the_nearest_field_beside_and_stop_at_the_sides() {
        let layout = two_columns();
        let (first_foot, second_head, second_foot) = (2, 3, 4);
        assert_eq!(layout.beside(first_foot, StepWay::Forward), second_foot);
        assert_eq!(layout.beside(second_head, StepWay::Back), 0);
        assert_eq!(layout.beside(first_foot, StepWay::Back), first_foot);
        assert!(layout.has_columns_beside(first_foot));
    }

    #[test]
    fn enter_on_a_trees_node_goes_to_the_top_of_its_panel() {
        let layout = two_columns();
        let (first_foot, second_head, second_foot) = (2, 3, 4);
        assert_eq!(layout.head_of_next_column(first_foot), second_head);
        assert_eq!(layout.head_of_next_column(second_foot), second_foot);
    }

    #[test]
    fn coming_up_from_below_and_turning_a_tab_keep_the_cursor_in_place() {
        let layout = two_columns();
        let first_foot = 2;
        assert_eq!(layout.entry_from_below(), Some(first_foot));
        let second_foot = 4;
        assert_eq!(layout.closest_field(layout.position(second_foot)), second_foot);
        assert_eq!(TabCursorMap::new(Vec::new()).entry_from_below(), None);
    }
}

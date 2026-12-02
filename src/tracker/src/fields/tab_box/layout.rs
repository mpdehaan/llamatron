// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where each field of a tab stands as the box lays it out, and where each arrow leads from it (`UX_DRAWING.md`'s
//! `SP3`): Up and Down keep to a column, Up at its head to the row of tabs and Down at its foot out under the box;
//! Left and Right go to the nearest field of the column beside, stopping at the sides; a tab turned to keeps the cursor
//! where it stood as near as it can.

use crate::keys::stepping::Step;

/// The band of the fields across a tab's top.
pub(super) const TOP_BAND: i64 = -1;
/// The column every field of a band starts in.
const FIRST_COLUMN: i64 = 0;

/// Where a field of a tab is drawn: its band of columns, its column among the band's, and the line its cursor stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabPosition {
    pub band: i64,
    pub column: i64,
    pub line: i64,
}

/// Where Up or Down from a field of a tab leads: to another of its fields, by its place among them; up to the row of
/// tabs; or down out under the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxMove {
    Field(usize),
    Tabs,
    Below,
}

/// A tab's fields as laid out, each by its place among them in the cursor's order.
pub struct TabLayout {
    positions: Vec<TabPosition>,
}

impl TabLayout {
    pub fn new(positions: Vec<TabPosition>) -> TabLayout {
        TabLayout { positions }
    }

    /// Where the field at a place stands.
    pub fn position(&self, here: usize) -> TabPosition {
        self.positions[here]
    }

    /// Where Down leads from the field at a place: the next field of its column, or the band under's nearest column's
    /// first, or out under the box.
    pub fn below(&self, here: usize) -> BoxMove {
        let spot = self.positions[here];
        let column = self.column_places(spot.band, spot.column);
        if let Some(later) = column.into_iter().find(|place| *place > here) {
            return BoxMove::Field(later);
        }
        let Some(band) = self.bands().into_iter().find(|band| *band > spot.band) else {
            return BoxMove::Below;
        };
        let near = self.column_near(band, spot.column);
        BoxMove::Field(self.column_places(band, near)[0])
    }

    /// Where Up leads from the field at a place: the field before in its column, or the band over's nearest column's
    /// last, or up to the row of tabs.
    pub fn above(&self, here: usize) -> BoxMove {
        let spot = self.positions[here];
        let column = self.column_places(spot.band, spot.column);
        if let Some(earlier) = column.into_iter().rfind(|place| *place < here) {
            return BoxMove::Field(earlier);
        }
        let Some(band) = self.bands().into_iter().rfind(|band| *band < spot.band) else {
            return BoxMove::Tabs;
        };
        let near = self.column_near(band, spot.column);
        self.column_places(band, near)
            .last()
            .map_or(BoxMove::Tabs, |place| BoxMove::Field(*place))
    }

    /// Where Left or Right leads from the field at a place: the nearest field of the column beside, or the same place.
    pub fn beside(&self, here: usize, step: Step) -> usize {
        let spot = self.positions[here];
        let places = self.column_places(spot.band, spot.column + step.offset());
        self.nearest(places, spot.line).unwrap_or(here)
    }

    /// The place of the field standing where a field of another tab stood.
    pub fn like(&self, spot: TabPosition) -> usize {
        let mut bands = self.bands();
        bands.sort_by_key(|band| (band - spot.band).abs());
        for band in bands {
            let same = self.column_places(band, spot.column);
            if let Some(found) = self.nearest(same, spot.line) {
                return found;
            }
        }
        0
    }

    /// Whether the field at a place has columns beside it in its band, which Left and Right move to.
    pub fn has_columns_beside(&self, here: usize) -> bool {
        let spot = self.positions[here];
        self.positions
            .iter()
            .any(|other| other.band == spot.band && other.column != spot.column)
    }

    /// Where Up from under the box leads: the last field of the first column of the last band, or None for a tab with
    /// no fields.
    pub fn from_below(&self) -> Option<usize> {
        let band = *self.bands().last()?;
        self.column_places(band, FIRST_COLUMN).last().copied()
    }

    /// The places of a column's fields, top to bottom.
    fn column_places(&self, band: i64, column: i64) -> Vec<usize> {
        (0..self.positions.len())
            .filter(|place| {
                self.positions[*place].band == band && self.positions[*place].column == column
            })
            .collect()
    }

    /// The bands that hold fields, top to bottom.
    fn bands(&self) -> Vec<i64> {
        let mut bands: Vec<i64> = self.positions.iter().map(|spot| spot.band).collect();
        bands.sort_unstable();
        bands.dedup();
        bands
    }

    /// A column of a band as near as there is to a column: the same, or the band's last.
    fn column_near(&self, band: i64, column: i64) -> i64 {
        let mut columns: Vec<i64> = self
            .positions
            .iter()
            .filter(|spot| spot.band == band)
            .map(|spot| spot.column)
            .collect();
        columns.sort_unstable();
        columns.dedup();
        if columns.contains(&column) {
            column
        } else {
            *columns.last().unwrap_or(&FIRST_COLUMN)
        }
    }

    /// The place among some whose field stands nearest a line, the higher of two as near, or None where there are none.
    fn nearest(&self, places: Vec<usize>, line: i64) -> Option<usize> {
        places.into_iter().min_by_key(|place| {
            let spot = self.positions[*place];
            ((spot.line - line).abs(), spot.line)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tab of one band of two columns: three fields down the first, on lines 0 to 2, and two down the second, on
    /// lines 0 and 1, the cursor's order the first column's then the second's.
    fn two_columns() -> TabLayout {
        let band = 0;
        let at = |column, line| TabPosition { band, column, line };
        let (first, second) = (0, 1);
        let (top, middle, bottom) = (0, 1, 2);
        TabLayout::new(vec![
            at(first, top),
            at(first, middle),
            at(first, bottom),
            at(second, top),
            at(second, middle),
        ])
    }

    /// Up and Down keep to a column: Up at its head goes to the row of tabs, Down at its foot out under the box.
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

    /// Left and Right go to the nearest field by line of the column beside, a shorter column's last, and stop at the
    /// sides.
    #[test]
    fn left_and_right_go_to_the_nearest_field_beside_and_stop_at_the_sides() {
        let layout = two_columns();
        let (first_foot, second_head, second_foot) = (2, 3, 4);
        assert_eq!(layout.beside(first_foot, Step::Forward), second_foot);
        assert_eq!(layout.beside(second_head, Step::Back), 0);
        assert_eq!(layout.beside(first_foot, Step::Back), first_foot);
        assert!(layout.has_columns_beside(first_foot));
    }

    /// Up from under the box comes in at the foot of the first column, and a tab turned to keeps the cursor where it
    /// stood as near as it can.
    #[test]
    fn coming_up_from_below_and_turning_a_tab_keep_the_cursor_in_place() {
        let layout = two_columns();
        let first_foot = 2;
        assert_eq!(layout.from_below(), Some(first_foot));
        let second_foot = 4;
        assert_eq!(layout.like(layout.position(second_foot)), second_foot);
        assert_eq!(TabLayout::new(Vec::new()).from_below(), None);
    }
}

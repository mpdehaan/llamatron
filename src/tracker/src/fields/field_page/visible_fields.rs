// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields that are visible on a settings page, grouped by where they are.

use std::cell::RefCell;
use std::rc::Rc;

use crate::fields::field::Field;
use crate::fields::field_page::form::PageSides;
use crate::fields::field_page::nodes::Node;
use crate::fields::tab_box::{BoxCursor, TabBox, TabCursorMap};
use crate::keys::stepping::{stepped_place, StepWay};
use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum FieldPlace {
    Sides,
    Above(usize),
    Tabs,
    InTab(usize),
    Below(usize),
    Button(usize),
}

impl Default for FieldPlace {
    fn default() -> FieldPlace {
        FieldPlace::Above(0)
    }
}

impl FieldPlace {
    fn index(self) -> usize {
        match self {
            FieldPlace::Sides | FieldPlace::Tabs => 0,
            FieldPlace::Above(index)
            | FieldPlace::InTab(index)
            | FieldPlace::Below(index)
            | FieldPlace::Button(index) => index,
        }
    }

    fn is_in_part_of(self, other: FieldPlace) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }

    pub(super) fn box_cursor(self) -> Option<BoxCursor> {
        match self {
            FieldPlace::Tabs => Some(BoxCursor::Tabs),
            FieldPlace::InTab(index) => Some(BoxCursor::Field(index)),
            _ => None,
        }
    }

    pub(super) fn is_in_tab(self) -> bool {
        matches!(self, FieldPlace::InTab(_))
    }

    pub(super) fn is_button(self) -> bool {
        matches!(self, FieldPlace::Button(_))
    }

    pub(super) fn is_under_box(self) -> bool {
        matches!(self, FieldPlace::Below(_) | FieldPlace::Button(_))
    }
}

impl From<BoxCursor> for FieldPlace {
    fn from(cursor: BoxCursor) -> FieldPlace {
        match cursor {
            BoxCursor::Tabs => FieldPlace::Tabs,
            BoxCursor::Field(index) => FieldPlace::InTab(index),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ButtonArrangement {
    #[default]
    Row,
    Stacked,
}

#[derive(Default)]
pub(super) struct VisibleFields {
    nodes: Vec<Node>,
    pub(super) sides: Option<PageSides>,
    side_row: Option<Field>,
    pub(super) above: Vec<Field>,
    tab_row: Option<Field>,
    pub(super) in_tab: Vec<Field>,
    pub(super) below: Vec<Field>,
    pub(super) buttons: Vec<Field>,
    pub(super) chosen: usize,
    /// The box's layouts worked out so far, since the legend reads one for every place of the cursor.
    box_layouts: RefCell<Vec<(BoxLayoutKey, Rc<TabCursorMap>)>>,
}

/// What a layout of the tab box depends on: the tab open, the box's width and the cell the cursor is on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct BoxLayoutKey {
    pub(super) tab: usize,
    pub(super) width: usize,
    pub(super) cell: usize,
}

impl VisibleFields {
    pub(super) fn of(
        nodes: Vec<Node>,
        chosen: usize,
        is_open: &dyn Fn(&Field) -> bool,
    ) -> VisibleFields {
        let mut visible = VisibleFields { chosen, ..VisibleFields::default() };
        let mut in_open_section = true;
        for node in &nodes {
            match node {
                Node::TabBox(tab_box) => visible.push_tab_box(tab_box),
                Node::Field(field) if field.is_heading() => {
                    visible.push_field(field);
                    in_open_section = is_open(field);
                }
                Node::Field(field) if in_open_section || field.is_button() => {
                    visible.push_field(field);
                }
                Node::Field(_) => {}
            }
        }
        visible.nodes = nodes;
        visible.choose_tab(chosen);
        visible.separate_buttons();
        visible
    }

    /// The fields with a tab of the box open, the tab's fields those the cursor reaches inside the box.
    pub(super) fn choose_tab(&mut self, chosen: usize) {
        self.chosen = chosen;
        let tab = self.tab_box().and_then(|tab_box| tab_box.tabs.get(chosen));
        self.in_tab =
            tab.map_or_else(Vec::new, |tab| tab.every_field().into_iter().cloned().collect());
    }

    /// The box's layout as `at` describes it, worked out by `lay_out` the first time it is asked for.
    pub(super) fn box_layout(
        &self,
        at: BoxLayoutKey,
        lay_out: impl FnOnce() -> TabCursorMap,
    ) -> Rc<TabCursorMap> {
        let found = self
            .box_layouts
            .borrow()
            .iter()
            .find(|(key, _)| *key == at)
            .map(|(_, map)| Rc::clone(map));
        found.unwrap_or_else(|| {
            let map = Rc::new(lay_out());
            self.box_layouts.borrow_mut().push((at, Rc::clone(&map)));
            map
        })
    }

    /// How many tabs the box has, one where the page has no box.
    pub(super) fn tab_count(&self) -> usize {
        self.tab_box().map_or(1, |tab_box| tab_box.tabs.len())
    }

    /// Every place the cursor can stand, each cell of a row of cells one.
    pub(super) fn cursor_stops(&self) -> Vec<(FieldPlace, usize)> {
        let cells = |place| self.field(place).map_or(1, |field| field.cells().len().max(1));
        let stops = |place| (0..cells(place)).map(move |cell| (place, cell));
        self.places().into_iter().flat_map(stops).collect()
    }

    pub(super) fn with_sides(self, sides: Option<PageSides>) -> VisibleFields {
        let side_row = sides.map(|_| Field::tab_row(labels::MSG_SIDES_LABEL));
        VisibleFields { sides, side_row, ..self }
    }

    fn push_tab_box(&mut self, tab_box: &TabBox) {
        self.tab_row = Some(Field::tab_row(&tab_box.label));
    }

    fn push_field(&mut self, field: &Field) {
        let part = if self.tab_row.is_some() { &mut self.below } else { &mut self.above };
        part.push(field.clone());
    }

    fn separate_buttons(&mut self) {
        let settings = if self.tab_row.is_some() { &mut self.below } else { &mut self.above };
        let last_setting = settings.iter().rposition(|field| !field.is_button());
        let first_button = last_setting.map_or(0, |index| index + 1);
        self.buttons = settings.split_off(first_button);
    }

    pub(super) fn tab_box(&self) -> Option<&TabBox> {
        self.nodes.iter().find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box),
            Node::Field(_) => None,
        })
    }

    pub(super) fn every_field(&self) -> impl Iterator<Item = &Field> {
        self.nodes.iter().filter_map(|node| match node {
            Node::Field(field) => Some(field.as_ref()),
            Node::TabBox(_) => None,
        })
    }

    pub(super) fn field(&self, place: FieldPlace) -> Option<&Field> {
        match place {
            FieldPlace::Sides => self.side_row.as_ref(),
            FieldPlace::Above(index) => self.above.get(index),
            FieldPlace::Tabs => self.tab_row.as_ref(),
            FieldPlace::InTab(index) => self.in_tab.get(index),
            FieldPlace::Below(index) => self.below.get(index),
            FieldPlace::Button(index) => self.buttons.get(index),
        }
    }

    pub(super) fn places(&self) -> Vec<FieldPlace> {
        let mut places = Vec::new();
        places.extend(self.side_row.as_ref().map(|_| FieldPlace::Sides));
        places.extend((0..self.above.len()).map(FieldPlace::Above));
        places.extend(self.tab_row.as_ref().map(|_| FieldPlace::Tabs));
        places.extend((0..self.in_tab.len()).map(FieldPlace::InTab));
        places.extend((0..self.below.len()).map(FieldPlace::Below));
        places.extend((0..self.buttons.len()).map(FieldPlace::Button));
        places
    }

    pub(super) fn places_where(&self, matches: impl Fn(&Field) -> bool) -> Vec<FieldPlace> {
        let mut places = self.places();
        places.retain(|place| self.field(*place).is_some_and(&matches));
        places
    }

    pub(super) fn clamped(&self, place: FieldPlace) -> FieldPlace {
        let mut places = self.places();
        if place != FieldPlace::Sides {
            // A page opens on what it holds, under its row of sides.
            places.retain(|each| *each != FieldPlace::Sides);
        }
        let at_or_above = places.iter().rfind(|each| **each <= place);
        at_or_above.or(places.first()).copied().unwrap_or_default()
    }

    pub(super) fn nearest_in_part(
        &self,
        place: FieldPlace,
        matches: impl Fn(&Field) -> bool,
    ) -> Option<FieldPlace> {
        let mut places = self.places_where(matches);
        places.retain(|each| each.is_in_part_of(place));
        places.into_iter().min_by_key(|each| each.index().abs_diff(place.index()))
    }

    pub(super) fn first_under_box(&self) -> Option<FieldPlace> {
        self.places().into_iter().find(|place| place.is_under_box())
    }

    /// Buttons that are side by side count as one stop.
    pub(super) fn step(
        &self,
        place: FieldPlace,
        step: StepWay,
        buttons: ButtonArrangement,
    ) -> FieldPlace {
        let mut places = self.places();
        if buttons == ButtonArrangement::Row {
            // The cursor's button stands for the whole row.
            let stop = if place.is_button() { place } else { FieldPlace::Button(0) };
            places.retain(|each| !each.is_button() || *each == stop);
        }
        let index = places.iter().position(|each| *each == place).unwrap_or(0);
        let next = stepped_place(index, places.len(), step);
        places.get(next).copied().unwrap_or(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::tab_box::{FieldTab, TabColumn};
    use crate::testing::test_names;

    fn setting() -> Field {
        Field::fixed(test_names::LEAD, "")
    }

    fn button() -> Field {
        Field::button(test_names::BASS, "", "")
    }

    fn node(field: Field) -> Node {
        Node::Field(Box::new(field))
    }

    fn page_with_box() -> VisibleFields {
        let column = TabColumn::new(None, vec![setting(), setting()]);
        let tab_box = TabBox { label: String::new(), tabs: vec![FieldTab::new("", vec![column])] };
        let nodes = vec![
            node(setting()),
            Node::TabBox(tab_box),
            node(setting()),
            node(button()),
            node(button()),
        ];
        VisibleFields::of(nodes, 0, &|_| true)
    }

    #[test]
    fn the_places_run_from_the_top_of_the_page_to_the_bottom() {
        let places = page_with_box().places();
        let expected = [
            FieldPlace::Above(0),
            FieldPlace::Tabs,
            FieldPlace::InTab(0),
            FieldPlace::InTab(1),
            FieldPlace::Below(0),
            FieldPlace::Button(0),
            FieldPlace::Button(1),
        ];
        assert_eq!(places, expected);
        assert!(places.is_sorted());
    }

    #[test]
    fn a_page_without_a_box_has_its_settings_above_and_its_buttons_apart() {
        let nodes = vec![node(setting()), node(setting()), node(button())];
        let visible = VisibleFields::of(nodes, 0, &|_| true);
        let expected = [FieldPlace::Above(0), FieldPlace::Above(1), FieldPlace::Button(0)];
        assert_eq!(visible.places(), expected);
    }

    #[test]
    fn a_place_past_its_part_stays_in_the_part() {
        let visible = page_with_box();
        let past = 9;
        assert_eq!(visible.clamped(FieldPlace::InTab(past)), FieldPlace::InTab(1));
        assert_eq!(visible.clamped(FieldPlace::Button(past)), FieldPlace::Button(1));
        let empty = VisibleFields::default();
        assert_eq!(empty.clamped(FieldPlace::Tabs), FieldPlace::default());
    }

    #[test]
    fn buttons_in_a_row_are_one_stop_and_stacked_buttons_are_each_a_stop() {
        let visible = page_with_box();
        let (first, second) = (FieldPlace::Button(0), FieldPlace::Button(1));
        let (row, stacked) = (ButtonArrangement::Row, ButtonArrangement::Stacked);
        assert_eq!(visible.step(FieldPlace::Below(0), StepWay::Forward, row), first);
        assert_eq!(visible.step(first, StepWay::Forward, row), first);
        assert_eq!(visible.step(second, StepWay::Forward, row), second);
        assert_eq!(visible.step(second, StepWay::Back, row), FieldPlace::Below(0));
        assert_eq!(visible.step(first, StepWay::Forward, stacked), second);
        assert_eq!(visible.step(second, StepWay::Back, stacked), first);
    }
}

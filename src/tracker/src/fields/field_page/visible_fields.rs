// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields a settings page shows now, in the page's parts: the settings above its tab box, the box, the settings
//! below it and the buttons. A place names a field by its part and its index there.

use crate::fields::field::Field;
use crate::fields::field_page::nodes::Node;
use crate::fields::tab_box::{BoxCursor, TabBox};
use crate::keys::stepping::{stepped_place, Step};

/// A field's place on a settings page. The places are ordered from the top of the page to the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum FieldPlace {
    /// A setting above the tab box, or any setting if the page has no box.
    Above(usize),
    /// The tab box's row of tabs.
    Tabs,
    /// A field of the chosen tab.
    InTab(usize),
    /// A setting below the tab box.
    Below(usize),
    Button(usize),
}

impl Default for FieldPlace {
    fn default() -> FieldPlace {
        FieldPlace::Above(0)
    }
}

impl FieldPlace {
    /// The place's index within its part.
    fn index(self) -> usize {
        match self {
            FieldPlace::Tabs => 0,
            FieldPlace::Above(index)
            | FieldPlace::InTab(index)
            | FieldPlace::Below(index)
            | FieldPlace::Button(index) => index,
        }
    }

    fn is_in_part_of(self, other: FieldPlace) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }

    /// The cursor's position in the tab box, or None if the place is outside it.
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

    /// Whether the place is under the tab box.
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

/// How a page's buttons stand: side by side in one row, or one to a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ButtonArrangement {
    #[default]
    Row,
    Stacked,
}

/// The fields a settings page shows now, by part, and the nodes they were built from.
#[derive(Default)]
pub(super) struct VisibleFields {
    nodes: Vec<Node>,
    pub(super) above: Vec<Field>,
    /// The field that stands for the tab box's row of tabs, if the page has a box.
    tab_row: Option<Field>,
    pub(super) in_tab: Vec<Field>,
    pub(super) below: Vec<Field>,
    pub(super) buttons: Vec<Field>,
    /// The index of the chosen tab.
    pub(super) chosen: usize,
}

impl VisibleFields {
    /// The fields of a page's nodes, with a tab chosen. A closed section hides its settings.
    pub(super) fn of(
        nodes: Vec<Node>,
        chosen: usize,
        is_open: &dyn Fn(&Field) -> bool,
    ) -> VisibleFields {
        let mut visible = VisibleFields {
            chosen,
            ..VisibleFields::default()
        };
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
        visible.take_buttons();
        visible
    }

    fn push_tab_box(&mut self, tab_box: &TabBox) {
        self.tab_row = Some(Field::tab_row(&tab_box.label));
        let tab = &tab_box.tabs[self.chosen];
        self.in_tab = tab.every_field().into_iter().cloned().collect();
    }

    fn push_field(&mut self, field: &Field) {
        let part = if self.tab_row.is_some() {
            &mut self.below
        } else {
            &mut self.above
        };
        part.push(field.clone());
    }

    /// Move the run of buttons at the end of the settings into the buttons' part.
    fn take_buttons(&mut self) {
        let settings = if self.tab_row.is_some() {
            &mut self.below
        } else {
            &mut self.above
        };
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

    /// Every field of the form outside the tab box, closed sections' included.
    pub(super) fn every_field(&self) -> impl Iterator<Item = &Field> {
        self.nodes.iter().filter_map(|node| match node {
            Node::Field(field) => Some(field.as_ref()),
            Node::TabBox(_) => None,
        })
    }

    /// The field at a place, if there is one.
    pub(super) fn field(&self, place: FieldPlace) -> Option<&Field> {
        match place {
            FieldPlace::Above(index) => self.above.get(index),
            FieldPlace::Tabs => self.tab_row.as_ref(),
            FieldPlace::InTab(index) => self.in_tab.get(index),
            FieldPlace::Below(index) => self.below.get(index),
            FieldPlace::Button(index) => self.buttons.get(index),
        }
    }

    /// The place of every visible field, from the top of the page to the bottom.
    pub(super) fn places(&self) -> Vec<FieldPlace> {
        let mut places: Vec<FieldPlace> = (0..self.above.len()).map(FieldPlace::Above).collect();
        places.extend(self.tab_row.as_ref().map(|_| FieldPlace::Tabs));
        places.extend((0..self.in_tab.len()).map(FieldPlace::InTab));
        places.extend((0..self.below.len()).map(FieldPlace::Below));
        places.extend((0..self.buttons.len()).map(FieldPlace::Button));
        places
    }

    /// The places whose fields pass a test, from the top of the page to the bottom.
    pub(super) fn places_where(&self, is_wanted: impl Fn(&Field) -> bool) -> Vec<FieldPlace> {
        let mut places = self.places();
        places.retain(|place| self.field(*place).is_some_and(&is_wanted));
        places
    }

    /// A place if it has a field, or else the nearest place above it, or else the page's first.
    pub(super) fn clamped(&self, place: FieldPlace) -> FieldPlace {
        let places = self.places();
        let at_or_above = places.iter().rfind(|each| **each <= place);
        at_or_above.or(places.first()).copied().unwrap_or_default()
    }

    /// The nearest place in a place's own part whose field passes a test.
    pub(super) fn nearest_in_part(
        &self,
        place: FieldPlace,
        is_wanted: impl Fn(&Field) -> bool,
    ) -> Option<FieldPlace> {
        let mut places = self.places_where(is_wanted);
        places.retain(|each| each.is_in_part_of(place));
        places
            .into_iter()
            .min_by_key(|each| each.index().abs_diff(place.index()))
    }

    /// The first place under the tab box, if anything is there.
    pub(super) fn first_under_box(&self) -> Option<FieldPlace> {
        self.places().into_iter().find(|place| place.is_under_box())
    }

    /// The place one step up or down the page. Up and Down treat buttons that stand in a row as one stop.
    pub(super) fn step(
        &self,
        place: FieldPlace,
        step: Step,
        buttons: ButtonArrangement,
    ) -> FieldPlace {
        let mut places = self.places();
        if buttons == ButtonArrangement::Row {
            // The button that stands for the row is the cursor's, or else the first.
            let stop = if place.is_button() {
                place
            } else {
                FieldPlace::Button(0)
            };
            places.retain(|each| !each.is_button() || *each == stop);
        }
        let here = places.iter().position(|each| *each == place).unwrap_or(0);
        let next = stepped_place(here, places.len(), step);
        places.get(next).copied().unwrap_or(place)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::scenario;

    use super::*;
    use crate::fields::tab_box::{Tab, TabColumn};

    fn setting() -> Field {
        Field::fixed(scenario::LEAD, "")
    }

    fn button() -> Field {
        Field::button(scenario::BASS, "", "")
    }

    fn node(field: Field) -> Node {
        Node::Field(Box::new(field))
    }

    /// A page of one setting, a tab box whose tab has two, one setting under the box, and two buttons.
    fn page_with_box() -> VisibleFields {
        let column = TabColumn::new(None, vec![setting(), setting()]);
        let tab_box = TabBox {
            label: String::new(),
            tabs: vec![Tab::new("", vec![column])],
        };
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
        let expected = [
            FieldPlace::Above(0),
            FieldPlace::Above(1),
            FieldPlace::Button(0),
        ];
        assert_eq!(visible.places(), expected);
    }

    #[test]
    fn a_place_past_its_part_stays_in_the_part() {
        let visible = page_with_box();
        let past = 9;
        assert_eq!(
            visible.clamped(FieldPlace::InTab(past)),
            FieldPlace::InTab(1)
        );
        assert_eq!(
            visible.clamped(FieldPlace::Button(past)),
            FieldPlace::Button(1)
        );
        let empty = VisibleFields::default();
        assert_eq!(empty.clamped(FieldPlace::Tabs), FieldPlace::default());
    }

    #[test]
    fn buttons_in_a_row_are_one_stop_and_stacked_buttons_are_each_a_stop() {
        let visible = page_with_box();
        let (first, second) = (FieldPlace::Button(0), FieldPlace::Button(1));
        let (row, stacked) = (ButtonArrangement::Row, ButtonArrangement::Stacked);
        assert_eq!(
            visible.step(FieldPlace::Below(0), Step::Forward, row),
            first
        );
        assert_eq!(visible.step(first, Step::Forward, row), first);
        assert_eq!(visible.step(second, Step::Forward, row), second);
        assert_eq!(visible.step(second, Step::Back, row), FieldPlace::Below(0));
        assert_eq!(visible.step(first, Step::Forward, stacked), second);
        assert_eq!(visible.step(second, Step::Back, stacked), first);
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The standard widgets every page and dialog is built from, each one type in its own file under the one widget trait,
//! and the low layer under them: the geometry of the screen in cells, the box characters worked out from their arms,
//! the frame, the one viewport every scrolled thing follows its cursor by, the map of what was drawn where, and the
//! theme table of roles.

pub mod arrange_grid;
pub mod boxes;
pub mod button;
pub mod choice_field;
pub mod dialog;
pub mod field_column;
pub mod frame;
pub mod from_above;
pub mod geometry;
pub mod grid_picker;
pub mod header;
pub mod horizontal_gauge;
pub mod inset_window;
pub mod key_columns;
pub mod key_grid;
pub mod keyboard;
pub mod label;
pub mod legend;
pub mod list;
pub mod list_cursor;
pub mod map;
pub mod number_field;
pub mod pick_many;
pub mod picker;
pub mod roll_grid;
pub mod row_grid;
pub mod scene_roll;
pub mod section_heading;
pub mod setting;
pub mod status_line;
pub mod step_grid;
pub mod tab_bar;
pub mod tab_box;
pub mod table;
pub mod text_field;
pub mod theme;
pub mod title_card;
pub mod toggle;
pub mod tree_view;
pub mod vertical_gauge;
pub mod viewport;
pub mod visualizer_area;

use crate::ui::keys::KeyItem;
use crate::ui::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;

/// What a key did to a widget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pressed {
    /// Nothing: the key passes to what holds the widget.
    Passed,
    /// The widget's cursor moved.
    Moved,
    /// The thing at a place of the widget was pressed or chosen, such as a button of a row.
    Chose(usize),
    /// The widget's work was finished, such as ENTER on a list of several choices picked.
    Finished,
}

/// What every widget of the tracker does: measures itself, draws itself, each piece by its role, adding to the map what
/// it drew where, gives the keys it offers where its cursor is, and does what a key does to it. A bigger widget holds
/// smaller ones and asks them, which is how one widget looks and behaves the same everywhere.
pub trait Widget {
    /// The size the widget takes with so much room across.
    fn measure(&self, width: usize) -> Size;

    /// The widget's lines with so much room across.
    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text>;

    /// The keys the widget offers where its cursor is, for the legend and F1.
    fn keys(&self) -> Vec<KeyItem> {
        Vec::new()
    }

    /// Do what a key does to the widget: the binding pressed, and the key itself, which an arrow's direction or a typed
    /// character needs.
    fn press(&mut self, _item: &KeyItem, _key: &str) -> Pressed {
        Pressed::Passed
    }
}

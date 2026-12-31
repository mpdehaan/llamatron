// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How an object describes what can be edited of it, for any front end to draw: its tabs, each a list of bands stacked
//! top to bottom, each band a list of columns side by side, each column an optional heading and groups of rows with a
//! gap between groups. A row is its label, its value (the object's own getter and setter), the values it allows, the
//! control that suits it, and when it shows. Nothing here is a terminal's: no widths, characters, colors or keys.

pub mod allowed;
pub mod block;
pub mod column;
pub(crate) mod column_group;
pub mod control;
pub mod described;
pub mod edited;
pub mod facts;
pub mod format;
pub mod icon;
pub mod inherited;
pub mod kind;
pub mod kinds;
pub mod listing;
pub(crate) mod most_lines;
pub mod picker;
pub mod plain;
pub mod ramp_graph;
pub mod refused;
pub mod row;
pub mod setting;
pub(crate) mod setting_switch;
pub mod settings;
pub mod settings_layout;
pub(crate) mod shown_rows;
pub(crate) mod tab;
pub mod tab_name;
pub mod text_limit;
pub mod typed;
pub mod value;
pub mod value_error;
pub mod visibility;
pub mod word;

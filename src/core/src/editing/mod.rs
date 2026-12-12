// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How an object describes what can be edited of it, for any front end to draw: its tabs, each a list of bands stacked
//! top to bottom, each band a list of columns side by side, each column an optional heading and groups of rows with a
//! gap between groups. A row is its label, its value (the object's own getter and setter), the values it allows, the
//! control that suits it, and when it shows. Nothing here is a terminal's: no widths, characters, colors or keys.

pub mod above;
pub mod allowed;
pub(crate) mod band;
pub(crate) mod column;
pub mod control;
pub mod described;
pub mod edited;
pub mod facts;
pub mod format;
pub mod kind;
pub mod kinds;
pub mod listing;
pub mod plain;
pub mod refusal;
pub mod row;
pub mod setting_declaration;
pub mod settings;
pub mod shown;
pub(crate) mod tab;
pub mod value;
pub mod word;

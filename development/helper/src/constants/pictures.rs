// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys and the words of a sound written with its rows and its pictures.

/// The instrument: its engine, its type, and what its pictures are worked out at.
pub(crate) const INSTRUMENT: &str = "instrument";
pub(crate) const ENGINE: &str = "engine";
pub(crate) const TYPE: &str = "type";
pub(crate) const PRESET: &str = "preset";
pub(crate) const RATE: &str = "rate";
pub(crate) const TEMPO: &str = "tempo";
pub(crate) const PARTS: &str = "parts";
/// A part of it: its name, how it is drawn, and its rows in their groups.
pub(crate) const NAME: &str = "name";
pub(crate) const DRAWN: &str = "drawn";
pub(crate) const REASON: &str = "reason";
pub(crate) const PICTURES: &str = "pictures";
pub(crate) const PORTRAIT: &str = "portrait";
pub(crate) const FLOWS: &str = "flows";
pub(crate) const SPECTRUM: &str = "spectrum";
pub(crate) const VALUES: &str = "values";
pub(crate) const NOTHING: &str = "nothing";
pub(crate) const GROUPS: &str = "groups";
pub(crate) const HEADING: &str = "heading";
pub(crate) const ROWS: &str = "rows";
/// A row: its label, its value as the page shows it, whether it is a gauge, and the numbers or the choices it takes.
pub(crate) const LABEL: &str = "label";
pub(crate) const VALUE: &str = "value";
/// A button among the rows, by its title.
pub(crate) const BUTTON: &str = "button";
/// Whether a switch is on, nothing for a row that is no switch.
pub(crate) const IS_ON: &str = "is_on";
pub(crate) const IS_GAUGE: &str = "is_gauge";
pub(crate) const PLACE: &str = "place";
pub(crate) const LIMITS: &str = "limits";
pub(crate) const CHOICES: &str = "choices";
pub(crate) const MOVES_PICTURE: &str = "moves_picture";
/// A picture: its source, its axes and its curves.
pub(crate) const SOURCE: &str = "source";
pub(crate) const ACROSS: &str = "across";
pub(crate) const UP: &str = "up";
pub(crate) const UNIT: &str = "unit";
pub(crate) const LOW: &str = "low";
pub(crate) const HIGH: &str = "high";
pub(crate) const GROWTH: &str = "growth";
pub(crate) const EVEN: &str = "even";
pub(crate) const LOGARITHMIC: &str = "logarithmic";
pub(crate) const CURVES: &str = "curves";
pub(crate) const DRAWN_AS: &str = "drawn_as";
pub(crate) const POINTS: &str = "points";

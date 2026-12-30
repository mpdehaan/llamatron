// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The graph that a column of settings shows beside them: the settings of a ramp in and a ramp out, how far apart its
//! levels are, and what a level is called there.

use crate::editing::format::Template;
use crate::editing::setting::SettingId;

/// How far apart a graph draws the levels of a ramp, each a percentage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelSpacing {
    /// Equal steps of percent are equally far apart, such as a velocity's.
    Percent,
    /// Equal steps of loudness are equally far apart, with silence at the foot, such as a volume's.
    Decibels,
    /// Each doubling is as far as the one before, such as a tempo's.
    Doublings,
}

/// The settings of one ramp: the level at its outer end, and how long it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampSettingIds {
    pub level: SettingId,
    pub over: SettingId,
}

/// A graph of a ramp in and a ramp out over the time that an object plays. A level is called what its setting shows, or
/// the setting's measure filled into a text, such as the tempo that a percentage comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampGraph {
    pub ramp_in: RampSettingIds,
    pub ramp_out: RampSettingIds,
    pub spacing: LevelSpacing,
    pub measured_as: Option<Template>,
}

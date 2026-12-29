// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws: their names and settings, and their rows in a pattern.

pub struct DrawWords;

impl DrawWords {
    pub const DIRECTION: &'static str = "direction";
    pub(crate) const SLOTS: &'static str = "slots";
}

/// The directions a draw takes beside a pattern's step directions.
pub struct DrawDirectionWords;

impl DrawDirectionWords {
    pub const SERIAL: &'static str = "serial";
    pub const ANY: &'static str = "any";
}

pub struct DrawUse;

impl DrawUse {
    pub const ADD: i64 = 1;
    pub const SUBTRACT: i64 = -1;
}

pub static DRAW_NAMES: &[&str] = &["AD", "BD", "CD", "DD", "ED", "FD", "GD", "HD"];

pub static DRAW_NOTE_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_note"),
    ("BD", "bd_note"),
    ("CD", "cd_note"),
    ("DD", "dd_note"),
    ("ED", "ed_note"),
    ("FD", "fd_note"),
    ("GD", "gd_note"),
    ("HD", "hd_note"),
];

pub static DRAW_VELOCITY_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_velocity"),
    ("BD", "bd_velocity"),
    ("CD", "cd_velocity"),
    ("DD", "dd_velocity"),
    ("ED", "ed_velocity"),
    ("FD", "fd_velocity"),
    ("GD", "gd_velocity"),
    ("HD", "hd_velocity"),
];

pub static DRAW_RESET_ROWS: &[(&str, &str)] = &[
    ("AD", "ad_reset"),
    ("BD", "bd_reset"),
    ("CD", "cd_reset"),
    ("DD", "dd_reset"),
    ("ED", "ed_reset"),
    ("FD", "fd_reset"),
    ("GD", "gd_reset"),
    ("HD", "hd_reset"),
];

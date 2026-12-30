// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

pub struct KeyName;

impl KeyName {
    pub const TAB: &'static str = "Tab";
    pub const SHIFT_TAB: &'static str = "Shift+Tab";
    pub const ENTER: &'static str = "ENTER";
    pub const BACKSPACE: &'static str = "Bksp";
    pub const SPACE: &'static str = "Space";
    pub const ESCAPE: &'static str = "ESC";
    /// Control's word, before the key pressed with it.
    pub const CONTROL: &'static str = "Ctrl+";
    pub const F1: &'static str = "F1";
    pub const F3: &'static str = "F3";
    pub const PAGE_UP: &'static str = "PgUp";
    pub const PAGE_DOWN: &'static str = "PgDn";
    pub const HOME: &'static str = "Home";
    pub const UP: &'static str = "↑";
    pub const DOWN: &'static str = "↓";
    pub const LEFT: &'static str = "←";
    pub const RIGHT: &'static str = "→";
}

pub struct LegendWord;

impl LegendWord {
    pub const CARRY: &'static str = "Carry";
    pub const DROP: &'static str = "Drop";
}

pub const MSG_SONG_WHAT: &str = "song ({name})";
pub const MSG_PATTERN_WHAT: &str = "pattern ({name})";
pub const MSG_SCALE_WHAT: &str = "scale ({name})";
pub const MSG_GROOVE_WHAT: &str = "groove ({name})";
pub const MSG_SCENE_WHAT: &str = "scene ({name})";
pub const MSG_TRACK_WHAT: &str = "track ({name})";
pub const MSG_PATTERN_GROUP_WHAT: &str = "pattern group ({name})";
pub const MSG_CELL_LENGTH_WHAT: &str = "cell length";

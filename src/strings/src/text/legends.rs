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
    pub const UP_DOWN: &'static str = "↑↓";
    pub const LEFT_RIGHT: &'static str = "←→";
}

pub const MSG_FROM_SUBGENRE_WHAT: &str = "from subgenre";
pub struct LegendWord;

impl LegendWord {
    pub const CARRY: &'static str = "carry";
    pub const DROP: &'static str = "drop";
    pub const RESET: &'static str = "reset";
    pub const CHOOSE: &'static str = "choose";
    pub const CLOSE: &'static str = "close";
}

/// A key's name in a legend drawn in a dialog, and the word after it saying what the key does.
pub const MSG_LEGEND_LABEL: &str = " {label} ";
pub const MSG_LEGEND_WHAT: &str = " {what}  ";
pub const MSG_PLACE_NOTE_WHAT: &str = "note";
pub const MSG_KEYSWITCH_OCTAVE_WHAT: &str = "octave";

pub const MSG_SONG_WHAT: &str = "song ({name})";
pub const MSG_PATTERN_WHAT: &str = "pattern ({name})";
pub const MSG_SCALE_WHAT: &str = "scale ({name})";
pub const MSG_GENERATOR_WHAT: &str = "{label} ({{name}})";
pub const MSG_LISTEN_WHAT: &str = "listen";
pub const MSG_LISTEN_WITH_BAND_WHAT: &str = "listen with band";
pub const MSG_EDIT_NOTES_WHAT: &str = "edit notes";
pub const MSG_STOP_LISTENING_WHAT: &str = "stop  ";
pub const MSG_PATTERN_DIRECTION_WHAT: &str = "use each pattern's direction";
pub const MSG_GROOVE_WHAT: &str = "groove ({name})";
pub const MSG_CELL_LENGTH_WHAT: &str = "cell length";
pub const MSG_ANOTHER_TAKE_WHAT: &str = "another take";
pub const MSG_APPLY_WHAT: &str = "apply";

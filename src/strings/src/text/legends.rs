// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub struct KeyName;

impl KeyName {
    pub const TAB: &'static str = "Tab";
    pub const ENTER: &'static str = "ENTER";
    pub const BACKSPACE: &'static str = "Bksp";
    pub const SPACE: &'static str = "Space";
    pub const ESCAPE: &'static str = "ESC";
    pub const CTRL_S: &'static str = "Ctrl+S";
    pub const CTRL_O: &'static str = "Ctrl+O";
    pub const CTRL_X: &'static str = "Ctrl+X";
    pub const CTRL_T: &'static str = "Ctrl+T";
    pub const CTRL_C: &'static str = "Ctrl+C";
    pub const CTRL_Z: &'static str = "Ctrl+Z";
    pub const CTRL_Y: &'static str = "Ctrl+Y";
    pub const F1: &'static str = "F1";
    pub const F3: &'static str = "F3";
    pub const A: &'static str = "A";
    pub const B: &'static str = "B";
    pub const C: &'static str = "C";
    pub const D: &'static str = "D";
    pub const E: &'static str = "E";
    pub const F: &'static str = "F";
    pub const G: &'static str = "G";
    pub const H: &'static str = "H";
    pub const I: &'static str = "I";
    pub const J: &'static str = "J";
    pub const K: &'static str = "K";
    pub const L: &'static str = "L";
    pub const M: &'static str = "M";
    pub const N: &'static str = "N";
    pub const O: &'static str = "O";
    pub const P: &'static str = "P";
    pub const Q: &'static str = "Q";
    pub const R: &'static str = "R";
    pub const S: &'static str = "S";
    pub const V: &'static str = "V";
    pub const W: &'static str = "W";
    pub const X: &'static str = "X";
    pub const Z: &'static str = "Z";
    pub const PERIOD: &'static str = ".";
    pub const SLASH: &'static str = "/";
    pub const LEFT_BRACKET: &'static str = "[";
    pub const RIGHT_BRACKET: &'static str = "]";
    pub const UP_DOWN: &'static str = "↑↓";
    pub const PAGE_UP: &'static str = "PgUp";
    pub const PAGE_DOWN: &'static str = "PgDn";
    pub const DIGITS: &'static str = "0-9";
    pub const ONE_TO_SIX: &'static str = "1-6";
    pub const NOTE_LETTERS: &'static str = "A-G";
}

pub const MSG_FROM_SUBGENRE_WHAT: &str = "from subgenre";
pub struct LegendWord;

impl LegendWord {
    pub const HELP: &'static str = "HELP";
    pub const BACK: &'static str = "back";
    pub const MOVE: &'static str = "move";
    pub const CARRY: &'static str = "carry";
    pub const DROP: &'static str = "drop";
    pub const ENDS: &'static str = "ends";
    pub const CHOOSE: &'static str = "choose";
    pub const CANCEL: &'static str = "CANCEL";
    pub const CLOSE: &'static str = "close";
    pub const START: &'static str = "start";
    pub const NO: &'static str = "NO";
    pub const ANSWER: &'static str = "answer";
    pub const ADD: &'static str = "add";
    pub const OPEN: &'static str = "open";
    pub const COPY: &'static str = "copy";
    pub const DELETE: &'static str = "delete";
    pub const RENAME: &'static str = "rename";
    pub const SORT: &'static str = "sort";
    pub const TOGGLE: &'static str = "toggle";
    pub const MORE: &'static str = "inc";
    pub const LESS: &'static str = "dec";
    pub const TYPE: &'static str = "type";
    pub const CLEAR: &'static str = "clear";
    pub const RESET: &'static str = "reset";
    pub const NEXT: &'static str = "next";
    pub const SETTINGS: &'static str = "settings";
    pub const INSERT_STEP: &'static str = "insert step";
    pub const REMOVE_STEP: &'static str = "remove step";
    pub const MUNGE: &'static str = "munge";
    pub const SAVE: &'static str = "SAVE";
    pub const UNDO: &'static str = "UNDO";
    pub const REDO: &'static str = "REDO";
    pub const EXPORT: &'static str = "EXPORT";
    pub const QUIT: &'static str = "QUIT";
    pub const SILENCE: &'static str = "SILENCE";
    pub const MUTE: &'static str = "mute";
    pub const PASTE: &'static str = "paste";
    pub const SOLO: &'static str = "solo";
}

pub const MSG_SONG_WHAT: &str = "song ({name})";
pub const MSG_PATTERN_WHAT: &str = "pattern ({name})";
pub const MSG_SCALE_WHAT: &str = "scale ({name})";
pub const MSG_GENERATOR_WHAT: &str = "{label} ({{name}})";
pub const MSG_LISTEN_WHAT: &str = "listen";
pub const MSG_LISTEN_WITH_BAND_WHAT: &str = "listen with band";
pub const MSG_EDIT_NOTES_WHAT: &str = "edit notes";
pub const MSG_STOP_LISTENING_WHAT: &str = "stop  ";
pub const MSG_LOAD_OVER_WHAT: &str = "load over";
pub const MSG_STEP_SIZE_WHAT: &str = "step size";
pub const MSG_TIME_SIGNATURE_WHAT: &str = "time signature";
pub const MSG_DIRECTION_WHAT: &str = "direction";
pub const MSG_SCALE_LENGTH_WHAT: &str = "scale length";
pub const MSG_PATTERN_DIRECTION_WHAT: &str = "use each pattern's direction";
pub const MSG_GROOVE_WHAT: &str = "groove ({name})";
pub const MSG_CELL_LENGTH_WHAT: &str = "cell length";
pub const MSG_ANOTHER_TAKE_WHAT: &str = "another take";
pub const MSG_APPLY_WHAT: &str = "apply";

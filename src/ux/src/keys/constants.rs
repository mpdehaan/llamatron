// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys' names: as the web engine gives them, and as the tracker's key tables name them
//! (`legacy/tracker/src/keys/constants/keys.rs`, and the terminal's naming in `legacy/tracker/src/main/terminal.rs`), which
//! the window keeps exactly.

pub const BACKSPACE: &str = "backspace";
pub const DOWN: &str = "down";
pub const END: &str = "end";
pub const ENTER: &str = "enter";
pub const ESCAPE: &str = "escape";
pub const F1: &str = "f1";
pub const F3: &str = "f3";
pub const HOME: &str = "home";
pub const LEFT: &str = "left";
pub const LEFT_BRACKET: &str = "[";
pub const PAGEDOWN: &str = "pagedown";
pub const PAGEUP: &str = "pageup";
pub const RIGHT: &str = "right";
pub const RIGHT_BRACKET: &str = "]";
pub const SHIFT_DOWN: &str = "shift+down";
pub const SHIFT_LEFT: &str = "shift+left";
pub const SHIFT_RIGHT: &str = "shift+right";
pub const SHIFT_TAB: &str = "shift+tab";
pub const SHIFT_UP: &str = "shift+up";
pub const SPACE: &str = "space";
pub const TAB: &str = "tab";
pub const UP: &str = "up";

/// The keys the web engine names by a word, each with the tracker's name for it alone and with Shift held. Delete
/// is the tracker's Backspace, as in the terminal.
pub const NAMED_KEYS: [(&str, &str, &str); 15] = [
    ("Enter", ENTER, ENTER),
    ("Escape", ESCAPE, ESCAPE),
    ("Backspace", BACKSPACE, BACKSPACE),
    ("Delete", BACKSPACE, BACKSPACE),
    ("Tab", TAB, SHIFT_TAB),
    ("ArrowUp", UP, SHIFT_UP),
    ("ArrowDown", DOWN, SHIFT_DOWN),
    ("ArrowLeft", LEFT, SHIFT_LEFT),
    ("ArrowRight", RIGHT, SHIFT_RIGHT),
    ("Home", HOME, HOME),
    ("End", END, END),
    ("PageUp", PAGEUP, PAGEUP),
    ("PageDown", PAGEDOWN, PAGEDOWN),
    ("F1", F1, F1),
    ("F3", F3, F3),
];

/// The web engine's name for the space bar.
pub const SPACE_BAR: &str = " ";

/// The marks the tracker's pages take as keys of their own, each its own name.
pub const MARKS: &str = ".[]/=+-#";

pub const CTRL_S: &str = "ctrl+s";
pub const CTRL_O: &str = "ctrl+o";
pub const CTRL_X: &str = "ctrl+x";
pub const CTRL_T: &str = "ctrl+t";
pub const CTRL_Z: &str = "ctrl+z";
pub const CTRL_Y: &str = "ctrl+y";
pub const CTRL_C: &str = "ctrl+c";

/// The letters taken with Control, each named as the tracker names it: "ctrl+" and the letter.
pub const CONTROL_LETTERS: [(&str, &str); 7] = [
    ("s", CTRL_S),
    ("o", CTRL_O),
    ("x", CTRL_X),
    ("t", CTRL_T),
    ("z", CTRL_Z),
    ("y", CTRL_Y),
    ("c", CTRL_C),
];

/// The letters and the mark the window's actions are pressed with, each its own name.
pub const A: &str = "a";
pub const B: &str = "b";
pub const D: &str = "d";
pub const E: &str = "e";
pub const F: &str = "f";
pub const G: &str = "g";
pub const H: &str = "h";
pub const I: &str = "i";
pub const K: &str = "k";
pub const L: &str = "l";
pub const M: &str = "m";
pub const O: &str = "o";
pub const P: &str = "p";
pub const R: &str = "r";
pub const S: &str = "s";
pub const W: &str = "w";
pub const X: &str = "x";
pub const PERIOD: &str = ".";
pub const J: &str = "j";
pub const N: &str = "n";
pub const C: &str = "c";
pub const V: &str = "v";
/// The digits that choose the sidebar's mode icons, in their order.
pub const ICON_DIGITS: [&str; 6] = ["1", "2", "3", "4", "5", "6"];
/// The keys the menu bar's shortcuts are pressed with beside Command, each its own name.
pub const Q: &str = "q";
pub const Z: &str = "z";
#[cfg(test)]
pub const Y: &str = "y";
pub const SLASH: &str = "/";

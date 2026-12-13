// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the keys a person presses, as the key bindings and the tests name them.

pub const A: &str = "a";
pub(crate) const B: &str = "b";
pub const BACKSPACE: &str = "backspace";
pub(crate) const C: &str = "c";
pub(crate) const CTRL_C: &str = "ctrl+c";
pub const CTRL_O: &str = "ctrl+o";
pub const CTRL_S: &str = "ctrl+s";
pub const CTRL_T: &str = "ctrl+t";
pub const CTRL_X: &str = "ctrl+x";
pub const CTRL_Y: &str = "ctrl+y";
pub const CTRL_Z: &str = "ctrl+z";
pub const D: &str = "d";
pub const DELETE: &str = "delete";
pub(crate) const DIGIT_0: &str = "0";
pub(crate) const DIGIT_1: &str = "1";
pub(crate) const DIGIT_2: &str = "2";
pub(crate) const DIGIT_3: &str = "3";
pub(crate) const DIGIT_4: &str = "4";
pub(crate) const DIGIT_5: &str = "5";
pub(crate) const DIGIT_6: &str = "6";
pub(crate) const DIGIT_7: &str = "7";
pub(crate) const DIGIT_8: &str = "8";
pub(crate) const DIGIT_9: &str = "9";
pub const DOWN: &str = "down";
pub(crate) const E: &str = "e";
pub(crate) const END: &str = "end";
pub const ENTER: &str = "enter";
pub const EQUALS: &str = "=";
pub(crate) const ESCAPE: &str = "escape";
pub(crate) const F: &str = "f";
pub const F1: &str = "f1";
pub const F3: &str = "f3";
pub(crate) const G: &str = "g";
pub(crate) const H: &str = "h";
pub(crate) const HASH: &str = "#";
pub(crate) const HOME: &str = "home";
pub(crate) const I: &str = "i";
pub(crate) const J: &str = "j";
pub(crate) const K: &str = "k";
pub(crate) const L: &str = "l";
pub const LEFT: &str = "left";
pub const LEFT_BRACKET: &str = "[";
pub(crate) const M: &str = "m";
pub const MINUS: &str = "-";
pub(crate) const N: &str = "n";
pub(crate) const O: &str = "o";
pub(crate) const P: &str = "p";
pub const PAGEDOWN: &str = "pagedown";
pub(crate) const PAGEUP: &str = "pageup";
pub(crate) const PERIOD: &str = ".";
pub const PLUS: &str = "+";
pub(crate) const Q: &str = "q";
pub(crate) const R: &str = "r";
/// The minus key as a screenshot's keys name it, by its word.
pub(crate) const RECORDED_MINUS: &str = "minus";
/// The plus key as a screenshot's keys name it, by its word.
pub(crate) const RECORDED_PLUS: &str = "plus";
/// The slash key as a screenshot's keys name it, by its word.
pub(crate) const RECORDED_SLASH: &str = "slash";
pub const RIGHT: &str = "right";
pub const RIGHT_BRACKET: &str = "]";
pub(crate) const S: &str = "s";
/// Every character a search starts with: the letters, the digits and the printable marks.
pub(crate) const SEARCH_STARTS: &[&str] = &[
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "!", "\"",
    "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", ":", ";", "<", "=", ">", "?",
    "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
];
/// Every key a search types once begun: the characters a search starts with, and Space.
pub(crate) const SEARCH_TYPES: &[&str] = &[
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "!", "\"",
    "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", ":", ";", "<", "=", ">", "?",
    "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~", SPACE,
];
pub(crate) const SHIFT_TAB: &str = "shift+tab";
pub const SLASH: &str = "/";
pub const SPACE: &str = "space";
pub const TAB: &str = "tab";
pub const UP: &str = "up";
pub(crate) const V: &str = "v";
pub const W: &str = "w";
pub(crate) const X: &str = "x";
pub(crate) const Z: &str = "z";

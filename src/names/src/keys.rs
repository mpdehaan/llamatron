// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the keys a person presses, as the key bindings and the tests name them.

pub const A: &str = "a";
pub const B: &str = "b";
pub const BACKSPACE: &str = "backspace";
pub const C: &str = "c";
pub const CTRL_C: &str = "ctrl+c";
pub const CTRL_O: &str = "ctrl+o";
pub const CTRL_S: &str = "ctrl+s";
pub const CTRL_T: &str = "ctrl+t";
pub const CTRL_X: &str = "ctrl+x";
pub const CTRL_Y: &str = "ctrl+y";
pub const CTRL_Z: &str = "ctrl+z";
pub const D: &str = "d";
pub const DELETE: &str = "delete";
pub const DIGIT_0: &str = "0";
pub const DIGIT_1: &str = "1";
pub const DIGIT_2: &str = "2";
pub const DIGIT_3: &str = "3";
pub const DIGIT_4: &str = "4";
pub const DIGIT_5: &str = "5";
pub const DIGIT_6: &str = "6";
pub const DIGIT_7: &str = "7";
pub const DIGIT_8: &str = "8";
pub const DIGIT_9: &str = "9";
pub const DOWN: &str = "down";
pub const E: &str = "e";
pub const END: &str = "end";
pub const ENTER: &str = "enter";
pub const EQUALS: &str = "=";
pub const ESCAPE: &str = "escape";
pub const F: &str = "f";
pub const F1: &str = "f1";
pub const F2: &str = "f2";
pub const F3: &str = "f3";
pub const G: &str = "g";
pub const H: &str = "h";
pub const HASH: &str = "#";
pub const HOME: &str = "home";
pub const I: &str = "i";
pub const J: &str = "j";
pub const K: &str = "k";
pub const L: &str = "l";
pub const LEFT: &str = "left";
pub const LEFT_BRACKET: &str = "[";
pub const M: &str = "m";
pub const MINUS: &str = "-";
pub const N: &str = "n";
pub const O: &str = "o";
pub const P: &str = "p";
pub const PAGEDOWN: &str = "pagedown";
pub const PAGEUP: &str = "pageup";
pub const PERIOD: &str = ".";
pub const PLUS: &str = "+";
pub const Q: &str = "q";
pub const R: &str = "r";
/// The minus key as the key tour records it, by its word.
pub const RECORDED_MINUS: &str = "minus";
/// The plus key as the key tour records it, by its word.
pub const RECORDED_PLUS: &str = "plus";
/// The slash key as the key tour records it, by its word.
pub const RECORDED_SLASH: &str = "slash";
pub const RIGHT: &str = "right";
pub const RIGHT_BRACKET: &str = "]";
pub const S: &str = "s";
/// Every character a search starts with: the letters, the digits and the printable marks.
pub const SEARCH_STARTS: &[&str] = &[
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "!", "\"",
    "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", ":", ";", "<", "=", ">", "?",
    "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
];
/// Every key a search types once begun: the characters a search starts with, and Space.
pub const SEARCH_TYPES: &[&str] = &[
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "!", "\"",
    "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", ":", ";", "<", "=", ">", "?",
    "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~", SPACE,
];
pub const SHIFT_TAB: &str = "shift+tab";
pub const SLASH: &str = "/";
pub const SPACE: &str = "space";
pub const T: &str = "t";
pub const TAB: &str = "tab";
pub const UP: &str = "up";
pub const V: &str = "v";
pub const W: &str = "w";
pub const X: &str = "x";
pub const Z: &str = "z";

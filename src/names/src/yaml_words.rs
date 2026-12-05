// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words YAML and JSON write a value with, and the keys of a file's corrections.

pub const FALSE: &str = "false";
pub const INF: &str = "inf";
pub const KINDS: &str = "kinds";
pub const NAN: &str = "nan";
pub const NO: &str = "no";
pub const NULL: &str = "null";
pub const STR: &str = "str";
pub const TRUE: &str = "true";
pub const USED: &str = "used";
pub const YAML_OFF: &str = "off";
pub const YAML_ON: &str = "on";
pub const YES: &str = "yes";
/// The marks YAML lays a value out with: a mapping's key ends at its colon, a list's item starts at its dash, and each
/// level of nesting is indented by two spaces.
pub const KEY_END: &str = ":";
pub const ITEM_START: &str = "-";
pub const INDENT: &str = "  ";
/// What JSON writes between a list's items and between a mapping's key and its value, with Python's default spacing.
pub const ITEM_SEPARATOR: &str = ", ";
pub const KEY_SEPARATOR: &str = ": ";

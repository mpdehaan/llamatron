// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words YAML and JSON write a value with.

pub const FALSE: &str = "false";
pub(crate) const KINDS: &str = "kinds";
pub(crate) const NO: &str = "no";
pub(crate) const NULL: &str = "null";
pub(crate) const STR: &str = "str";
pub const TRUE: &str = "true";
pub(crate) const YAML_OFF: &str = "off";
pub(crate) const YAML_ON: &str = "on";
pub(crate) const YES: &str = "yes";
/// What JSON writes between a list's items and between a mapping's key and its value, with Python's default spacing.
pub(crate) const ITEM_SEPARATOR: &str = ", ";
pub(crate) const KEY_SEPARATOR: &str = ": ";

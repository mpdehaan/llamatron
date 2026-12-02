// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a settings page's form: a field or a tab box of fields.

use crate::fields::field::Field;
use crate::fields::tab_box::TabBox;

/// A part of a settings page's form: a field, or a tab box of fields.
pub enum Node {
    Field(Box<Field>),
    TabBox(TabBox),
}

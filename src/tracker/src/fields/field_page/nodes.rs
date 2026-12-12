// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a settings page.

use crate::fields::field::Field;
use crate::fields::tab_box::TabBox;

pub(crate) enum Node {
    Field(Box<Field>),
    TabBox(TabBox),
}

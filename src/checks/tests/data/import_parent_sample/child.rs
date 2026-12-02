// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample file for the tests of the check of import groups, beside its parent module: each line the check must
//! report ends with the comment `flagged`, and every other line must pass.

use std::collections::BTreeSet;

use super::formatting::Display; // flagged
use super::{BTreeMap, Defined};

/// An item between the file's use lines, after which a line may name the parent again.
const PLACE: usize = 0;

use super::HashMap; // flagged

/// A module of the file, whose parent is the file itself and is not read.
mod inner {
    use super::BTreeSet;
}

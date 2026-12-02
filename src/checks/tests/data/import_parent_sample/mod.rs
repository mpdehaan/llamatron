// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample parent module for the tests of the check of import groups: it only imports some names, hands one on
//! for others to use, and defines one of its own.

use std::collections::HashMap;
use std::fmt as formatting;

pub(crate) use std::collections::BTreeMap;

mod child;

/// A name the parent defines, which its files take from it.
pub(crate) struct Defined;

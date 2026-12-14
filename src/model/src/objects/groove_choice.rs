// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's or a track's choice of groove: one of the set's grooves by its name, or no groove at all, which the file
//! writes as false.

use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_strings::labels::MSG_NO_GROOVE_LABEL;

use crate::file::constants::file_format::GrooveWords;
use crate::objects::rename::{NamesItems, Rename};

/// A groove's name as a person reads it, on every page and in every list and picker: the factory groove that plays
/// straight as "no groove", any other as it is named.
pub fn groove_label(name: &str) -> &str {
    if name == GrooveWords::NO_GROOVE {
        MSG_NO_GROOVE_LABEL
    } else {
        name
    }
}

/// A scene's or a track's choice of groove: one of the set's grooves by its name, or no groove at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GrooveChoice {
    Named(String),
    #[default]
    Without,
}

impl NamesItems for GrooveChoice {
    fn renamed(self, rename: &Rename<'_>) -> GrooveChoice {
        match self {
            GrooveChoice::Named(name) => GrooveChoice::Named(name.renamed(rename)),
            GrooveChoice::Without => GrooveChoice::Without,
        }
    }
}

/// A groove choice as a page shows and edits it: a groove's name, or no groove as false.
impl AsPlain for GrooveChoice {
    fn to_plain(&self) -> PlainValue {
        match self {
            GrooveChoice::Named(name) => PlainValue::Text(name.clone()),
            GrooveChoice::Without => PlainValue::Flag(false),
        }
    }

    fn from_plain(plain: &PlainValue) -> Option<GrooveChoice> {
        match plain {
            PlainValue::Text(name) => Some(GrooveChoice::Named(name.clone())),
            PlainValue::Flag(false) => Some(GrooveChoice::Without),
            _ => None,
        }
    }
}

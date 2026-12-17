// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length as a file writes it, such as an Accompaniment's Bar: a count of bars, or a length in whole notes, always as
//! written text.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::value_error::ValueError;

use crate::schema::validation::{time_length, BarsOrLength};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WrittenLength {
    written: String,
}

impl WrittenLength {
    /// The length as it is written.
    pub fn as_written(&self) -> &str {
        &self.written
    }

    /// The length it stands for, where it is one.
    pub fn length(&self) -> Option<BarsOrLength> {
        time_length(&Data::text(&self.written)).ok()
    }
}

impl AsPlain for WrittenLength {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Text(self.written.clone())
    }

    fn from_plain(plain: &PlainValue) -> Option<WrittenLength> {
        let written = match plain {
            PlainValue::Whole(whole_notes) => whole_notes.to_string(),
            PlainValue::Text(text) => text.clone(),
            _ => return None,
        };
        Some(WrittenLength { written })
    }

    /// The length a typed text stands for, such as 3/8 or 8 bars; refused where it is no length.
    fn typed(text: &str) -> Result<WrittenLength, ValueError> {
        let written = text.trim().to_string();
        time_length(&Data::text(&written)).map_err(|refusal| refusal.error)?;
        Ok(WrittenLength { written })
    }
}

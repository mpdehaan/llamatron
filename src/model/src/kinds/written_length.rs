// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A length as a file writes it, such as how long a scene's shape takes: a whole count of bars as a number, any other
//! length as written.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::{AsPlain, PlainValue};

use crate::schema::validation::{time_length, BarsOrLength};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WrittenLengthKind {
    written: String,
}

impl WrittenLengthKind {
    /// The length as it is written.
    pub fn as_written(&self) -> &str {
        &self.written
    }

    /// The length it stands for, where it is one.
    pub fn length(&self) -> Option<BarsOrLength> {
        time_length(&self.data()).ok()
    }

    /// The length as a file holds it: a whole count of bars as a number, any other length as written.
    fn data(&self) -> Data {
        self.written.parse::<i64>().map_or_else(|_| Data::text(&self.written), Data::whole)
    }
}

impl AsPlain for WrittenLengthKind {
    fn to_plain(&self) -> PlainValue {
        match self.data() {
            Data::Whole(_) => PlainValue::Whole(self.written.parse().unwrap_or_default()),
            _ => PlainValue::Text(self.written.clone()),
        }
    }

    fn from_plain(plain: &PlainValue) -> Option<WrittenLengthKind> {
        let written = match plain {
            PlainValue::Whole(bars) => bars.to_string(),
            PlainValue::Text(text) => text.clone(),
            _ => return None,
        };
        Some(WrittenLengthKind { written })
    }
}

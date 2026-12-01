// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's heading: its open or closed mark and its name, marked where a value inside is set.

use crate::fields::drawing::{FieldPlace, Looks, RowLook};
use crate::fields::field::{Field, Kind};
use crate::ui::text::Text;

#[derive(Debug)]
pub(crate) struct HeadingLook;

impl RowLook for HeadingLook {
    fn lines(&self, row: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        let Kind::Heading(heading) = &row.kind else {
            return Vec::new();
        };
        let open = (looks.open)(row);
        vec![heading.line(open, place.here, place.label_width)]
    }

    fn may_leave_a_gap(&self) -> bool {
        false
    }
}

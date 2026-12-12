// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A frequency as a gauge of one shows it.

use llamatron_strings::{shown, synths};

use crate::prelude::*;

pub(crate) fn hertz_text(hertz: f64) -> String {
    let (tens, thousand) = (10.0, 1000.0);
    if hertz < tens {
        named(synths::MSG_TENTHS_HERTZ_SHOWN, &[(fill::NUMBER, hertz.into())])
    } else if hertz < thousand {
        shown::hertz(hertz.round() as i64)
    } else {
        named(synths::MSG_KILOHERTZ_SHOWN, &[(fill::NUMBER, (hertz / thousand).into())])
    }
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes fields that are drawn as gauges.

use llamatron_strings::{shown, synths};

use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::{gauge_origin, GaugeLayout, TextGauge};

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

pub(crate) struct BoundedNumber<'a> {
    pub number: i64,
    pub lowest: i64,
    pub highest: i64,
    pub value: &'a str,
    pub layout: GaugeLayout,
}

/// A bounded number drawn as its gauge with its value beside it, for a field that builds the rest itself.
pub(crate) fn bounded_gauge_text(bounded: &BoundedNumber<'_>) -> String {
    let BoundedNumber { number, lowest, highest, value, layout } = *bounded;
    let gauge = TextGauge {
        origin: gauge_origin(lowest, highest),
        share: (number - lowest) as f64 / (highest - lowest).max(1) as f64,
        value,
        layout,
    };
    gauge.shown()
}

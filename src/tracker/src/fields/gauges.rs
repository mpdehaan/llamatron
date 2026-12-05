// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes fields that are drawn as gauges.

use llamatron_names::fill;
use llamatron_strings::{named, shown, synths};

use crate::fields::controls::number::{Strides, STEPS_OF_ONE};
use crate::fields::field::{Field, NumberField};
use crate::widgets::controls::horizontal_gauge::{
    gauge_origin, GaugeLayout, HorizontalGauge, TextGauge,
};

pub(crate) fn hertz_text(hertz: f64) -> String {
    let (tens, thousand) = (10.0, 1000.0);
    if hertz < tens {
        named(
            synths::MSG_TENTHS_HERTZ_SHOWN,
            &[(fill::NUMBER, hertz.into())],
        )
    } else if hertz < thousand {
        shown::hertz(hertz.round() as i64)
    } else {
        named(
            synths::MSG_KILOHERTZ_SHOWN,
            &[(fill::NUMBER, (hertz / thousand).into())],
        )
    }
}

pub(crate) struct BoundedNumber<'a> {
    pub number: i64,
    pub lowest: i64,
    pub highest: i64,
    pub value: &'a str,
    pub layout: GaugeLayout,
}

pub(crate) fn bounded_gauge(label: &str, bounded: &BoundedNumber<'_>) -> Field {
    strided_bounded_gauge(label, bounded, STEPS_OF_ONE)
}

/// A bounded number's gauge that `[` and `]` step by a stride, such as five for a percentage.
pub(crate) fn strided_bounded_gauge(
    label: &str,
    bounded: &BoundedNumber<'_>,
    strides: Strides,
) -> Field {
    Field::number(NumberField {
        label,
        number: Some(bounded.number),
        lowest: Some(bounded.lowest),
        highest: Some(bounded.highest),
        start: bounded.lowest,
        shown: Some(bounded_gauge_text(bounded)),
        strides: Some(strides),
        ..NumberField::default()
    })
}

/// A bounded number drawn as its gauge with its value beside it, for a field that builds the rest itself.
pub(crate) fn bounded_gauge_text(bounded: &BoundedNumber<'_>) -> String {
    let BoundedNumber {
        number,
        lowest,
        highest,
        value,
        layout,
    } = *bounded;
    let gauge = TextGauge {
        origin: gauge_origin(lowest, highest),
        share: (number - lowest) as f64 / (highest - lowest).max(1) as f64,
        value,
        layout,
    };
    gauge.shown()
}

pub(crate) fn gauge(label: &str, gauge: &HorizontalGauge<'_>) -> Field {
    strided_gauge(label, gauge, STEPS_OF_ONE)
}

pub(crate) fn strided_gauge(label: &str, gauge: &HorizontalGauge<'_>, strides: Strides) -> Field {
    Field::number(NumberField {
        strides: Some(strides),
        label,
        number: Some(gauge.number),
        lowest: Some(gauge.lowest),
        highest: Some(gauge.highest),
        start: gauge.lowest,
        shown: Some(gauge.shown()),
        ..NumberField::default()
    })
}

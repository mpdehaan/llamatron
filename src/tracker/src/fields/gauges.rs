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
    pub cells: usize,
    pub layout: GaugeLayout,
}

pub(crate) fn bounded_gauge(label: &str, bounded: &BoundedNumber<'_>) -> Field {
    let BoundedNumber {
        number,
        lowest,
        highest,
        value,
        cells,
        layout,
    } = *bounded;
    let gauge = TextGauge {
        origin: gauge_origin(lowest, highest),
        share: (number - lowest) as f64 / (highest - lowest).max(1) as f64,
        cells,
        value,
        layout,
    };
    Field::number(NumberField {
        label,
        number: Some(number),
        lowest: Some(lowest),
        highest: Some(highest),
        start: lowest,
        shown: Some(gauge.shown()),
        ..NumberField::default()
    })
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

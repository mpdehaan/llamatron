// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gauge fields a settings page shows for a number with ends, each drawn as a horizontal gauge, and how a rate in
//! hertz is read.

use llamatron_names::fill;
use llamatron_strings::{named, shown, synths};

use crate::fields::controls::number::{Strides, STEPS_OF_ONE};
use crate::fields::field::{Field, NumberField};
use crate::widgets::controls::horizontal_gauge::{
    Breadth, HorizontalGauge, WordedGauge, GAUGE_CELLS,
};

/// Hertz as a rate is read: tenths below ten, whole hertz below a thousand, then kilohertz.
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

/// A whole number between its ends whose value a gauge shows as given: the number, its ends, and its value's text.
pub(crate) struct Bounded<'a> {
    pub number: i64,
    pub lowest: i64,
    pub highest: i64,
    pub value: &'a str,
}

/// A gauge field of an id and a label for a whole number with ends, its bar filled from the lowest and its value shown
/// as given.
pub(crate) fn bounded_gauge(label: &str, bounded: &Bounded<'_>) -> Field {
    let Bounded {
        number,
        lowest,
        highest,
        value,
    } = *bounded;
    let worded = WordedGauge {
        share: (number - lowest) as f64 / (highest - lowest).max(1) as f64,
        cells: GAUGE_CELLS,
        value,
        breadth: Breadth::Field,
    };
    Field::number(NumberField {
        label,
        number: Some(number),
        lowest: Some(lowest),
        highest: Some(highest),
        start: lowest,
        shown: Some(worded.shown()),
        ..NumberField::default()
    })
}

/// A field of an id and a label drawn as a gauge, which steps and is typed as its number between the gauge's ends.
pub(crate) fn gauge(label: &str, gauge: &HorizontalGauge<'_>) -> Field {
    strided_gauge(label, gauge, STEPS_OF_ONE)
}

/// A field drawn as a gauge, which `[` and `]` step by strides that grow with its number.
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

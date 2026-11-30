// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gauge fields a settings page shows for a number with ends, each drawn as a horizontal gauge, and how a rate in
//! hertz is read.

use llamatron_names::fill;
use llamatron_strings::{named, synths};

use crate::forms::nodes::{Field, NumberField};
use crate::widgets::horizontal_gauge::{gauge_bar, HorizontalGauge, GAUGE_CELLS};

/// Hertz as a rate is read: tenths below ten, whole hertz below a thousand, then kilohertz.
pub(crate) fn hertz_shown(hertz: f64) -> String {
    let (tens, thousand) = (10.0, 1000.0);
    if hertz < tens {
        named(
            synths::MSG_TENTHS_HERTZ_SHOWN,
            &[(fill::NUMBER, hertz.into())],
        )
    } else if hertz < thousand {
        named(
            synths::MSG_HERTZ_SHOWN,
            &[(fill::NUMBER, (hertz.round() as i64).into())],
        )
    } else {
        named(
            synths::MSG_KILOHERTZ_SHOWN,
            &[(fill::NUMBER, (hertz / thousand).into())],
        )
    }
}

/// A gauge field of a whole number with ends, its bar filled from the lowest and its value shown as given.
pub(crate) fn bounded_gauge(
    id: usize,
    label: &str,
    number: i64,
    range: (i64, i64),
    value_shown: &str,
) -> Field {
    let (lowest, highest) = range;
    let share = (number - lowest) as f64 / (highest - lowest).max(1) as f64;
    let bar = gauge_bar(share, GAUGE_CELLS);
    let shown = named(
        synths::MSG_SOUND_GAUGE,
        &[
            (fill::GAUGE, bar.as_str().into()),
            (fill::VALUE, value_shown.into()),
        ],
    );
    Field::number(NumberField {
        id,
        label,
        number: Some(number),
        lowest: Some(lowest),
        highest: Some(highest),
        start: lowest,
        shown: Some(shown),
    })
}

/// A field of an id and a label drawn as a gauge, which steps and is typed as its number between the gauge's ends.
pub(crate) fn gauge(id: usize, label: &str, gauge: &HorizontalGauge<'_>) -> Field {
    Field::number(NumberField {
        id,
        label,
        number: Some(gauge.number),
        lowest: Some(gauge.lowest),
        highest: Some(gauge.highest),
        start: gauge.lowest,
        shown: Some(gauge.shown()),
    })
}

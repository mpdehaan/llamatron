// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gauges a settings page shows for a number with ends: a bar of cells as full as the number is between its
//! ends, then the number in its unit.

use llamatron_names::fill;
use llamatron_strings::{named, synths};

use crate::forms::nodes::{Field, NumberField};

/// How many cells a gauge's bar takes.
pub(crate) const GAUGE_CELLS: usize = 12;

/// A gauge's text: a bar of cells as full as the number is between its ends, then the number in its unit.
pub(crate) fn gauge_text(
    number: i64,
    lowest: i64,
    highest: i64,
    cells: usize,
    unit: &str,
    logarithmic: bool,
    divisor: i64,
) -> String {
    let share = if logarithmic {
        ((number - lowest) as f64).ln_1p() / ((highest - lowest) as f64).ln_1p()
    } else {
        (number - lowest) as f64 / (highest - lowest) as f64
    };
    let gauge = gauge_bar(share, cells);
    let value = if divisor == 1 {
        named(unit, &[(fill::NUMBER, number.into())])
    } else {
        named(
            unit,
            &[(fill::NUMBER, (number as f64 / divisor as f64).into())],
        )
    };
    named(
        synths::MSG_SOUND_GAUGE,
        &[
            (fill::GAUGE, gauge.as_str().into()),
            (fill::VALUE, value.as_str().into()),
        ],
    )
}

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

/// A gauge's bar, as many of its cells full as a share from 0 to 1 of the way along.
pub(crate) fn gauge_bar(share: f64, cells: usize) -> String {
    let filled = ((share * cells as f64).round_ties_even() as usize).min(cells);
    format!(
        "{}{}",
        synths::MSG_SOUND_GAUGE_FULL.repeat(filled),
        synths::MSG_SOUND_GAUGE_EMPTY.repeat(cells - filled)
    )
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

/// A gauge field of a whole number; how says whether it grows logarithmically and what the number is divided by to be shown.
pub(crate) fn gauge(
    id: usize,
    label: &str,
    number: i64,
    range: (i64, i64),
    cells: usize,
    unit: &str,
    how: (bool, i64),
) -> Field {
    let (lowest, highest) = range;
    let (logarithmic, divisor) = how;
    let shown = gauge_text(number, lowest, highest, cells, unit, logarithmic, divisor);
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

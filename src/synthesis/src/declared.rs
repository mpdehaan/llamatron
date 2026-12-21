// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of key the parts' settings share, each made once: a number drawn as a gauge in a unit, a share in
//! percent, a number bounded in a unit of its own, a time in milliseconds, a shelf's gain in decibels, a number shown by
//! the zone it is in, a choice among numbers each shown by its text, and an LFO's Rate across its Speed.

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::format::{Format, ReadoutKind, Zone};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths;
use llamatron_strings::text::fill;

use crate::synth::speeds;
use crate::{Unit, FULL_PERCENT};

/// The hundredths in one of a unit.
const HUNDREDTHS: i64 = 100;

/// A Rate in percent across an LFO's Speed's span, drawn as an even gauge and shown with the hertz it gives there.
pub(crate) const fn lfo_rate(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(0, FULL_PERCENT))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(
            Format::filled(synths::MSG_LFO_RATE_SHOWN, fill::PERCENT)
                .measured(fill::HERTZ, ReadoutKind::Hertz),
        )
        .defaulting_to(speeds::DEFAULT_RATE_PERCENT)
}

/// A whole number between its ends, drawn as a gauge growing and stepping as its unit does, shown in its unit.
pub(crate) const fn gauge(
    name: &'static str,
    label: &'static str,
    (lowest, highest): (i64, i64),
    unit: Unit,
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(lowest, highest))
        .drawn(ControlKind::Gauge(Gauge { growth: unit.growth(), strides: unit.strides() }))
        .formatted_as(Format::filled(unit.template(), fill::NUMBER).divided_by(unit.divisor()))
}

/// A share from none to all, in whole percent, drawn as a gauge stepping by fives.
pub(crate) const fn percent(
    name: &'static str,
    label: &'static str,
    start: i64,
) -> Setting<WholeKind> {
    gauge(name, label, (0, FULL_PERCENT), Unit::Percent).defaulting_to(start)
}

/// A whole number between its ends, drawn as an even gauge stepping by ones, shown filled into its unit's text.
pub(crate) const fn bounded(
    name: &'static str,
    label: &'static str,
    (lowest, highest): (i64, i64),
    unit: &'static str,
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(lowest, highest))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(Format::filled(unit, fill::NUMBER))
}

/// A share from full one way to full the other, in whole percent, none in its middle, drawn as a gauge stepping by
/// fives.
pub(crate) const fn signed_percent(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(-FULL_PERCENT, FULL_PERCENT))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::PERCENT)))
        .formatted_as(Format::filled(synths::MSG_SIGNED_PERCENT_SHOWN, fill::NUMBER))
}

/// A time in milliseconds between its ends, drawn as a gauge stepping coarser as it grows.
pub(crate) const fn milliseconds(
    name: &'static str,
    label: &'static str,
    (lowest, highest): (i64, i64),
) -> Setting<WholeKind> {
    gauge(name, label, (lowest, highest), Unit::Milliseconds)
}

/// A shelf's gain, up to its most decibels either way in steps of a decibel or a part of one, drawn from its middle and
/// shown in decibels with its sign.
pub(crate) const fn shelf(
    name: &'static str,
    label: &'static str,
    most: i64,
    steps_a_decibel: i64,
) -> Setting<WholeKind> {
    let decibels =
        if steps_a_decibel == 1 { synths::MSG_DB_SHOWN } else { synths::MSG_TENTHS_DB_SHOWN };
    let steps = most * steps_a_decibel;
    Setting::new(name, label, WholeKind::between(-steps, steps))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(
            Format::filled(decibels, fill::NUMBER).divided_by(steps_a_decibel).with_plus_sign(),
        )
}

/// A number either way in hundredths, up to its most hundredths, drawn from its middle and shown in its unit's text,
/// which writes it to the hundredth with its sign, such as a detune in half steps.
pub(crate) const fn hundredths(
    name: &'static str,
    label: &'static str,
    most: i64,
    unit: &'static str,
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(-most, most))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(Format::filled(unit, fill::NUMBER).divided_by(HUNDREDTHS))
}

/// A whole number from none to its highest, drawn as an even gauge and shown as the zone it is in says.
pub(crate) const fn zoned(
    name: &'static str,
    label: &'static str,
    highest: i64,
    zones: &'static [Zone],
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(0, highest))
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .formatted_as(Format::zoned(zones, fill::NUMBER))
}

/// One of a list of whole numbers, each shown by its text, such as a filter's slopes.
pub(crate) const fn steps(
    name: &'static str,
    label: &'static str,
    values: &'static [i64],
    shown: fn(i64) -> String,
) -> Setting<ListedNumberKind> {
    Setting::new(name, label, ListedNumberKind::shown_by(values, shown))
}

/// A step of a chip's rate table, from none to its last, stepped by ones and shown with the milliseconds the table gives
/// that step.
pub(crate) const fn rate_step(
    name: &'static str,
    label: &'static str,
    milliseconds: &'static [i64],
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(0, milliseconds.len() as i64 - 1))
        .drawn(ControlKind::Stepped)
        .formatted_as(
            Format::filled(synths::MSG_SID_RATE_SHOWN, fill::NUMBER)
                .measured(fill::MILLISECONDS, ReadoutKind::Listed(milliseconds)),
        )
}

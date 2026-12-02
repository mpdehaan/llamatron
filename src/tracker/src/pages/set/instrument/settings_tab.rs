// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Instrument page's Settings tab: the instrument's Name, and the velocity its notes get.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::defaults::DEFAULT_VELOCITY;
use llamatron_model::schema::tables::file_format::InstrumentSetting;
use llamatron_model::schema::tables::limits::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};
use llamatron_names::fill;
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_strings::{labels, marks, named, synths};

use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::{Field, NumberField};
use crate::fields::tab_box::{Tab, TabColumn};

/// The most an instrument's accent adds to a note's velocity.
const MOST_INSTRUMENT_ACCENT: i64 = 127;
const DEFAULT_ACCENT: i64 = 0;

/// An accent as its field shows it.
fn accent_shown(accent: i64) -> String {
    named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())])
}

/// A share of a note's velocity as its field shows it.
fn percent_shown(percent: i64) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// The velocity a step without one plays at.
fn default_velocity_field(instrument: &Instrument) -> Field {
    let in_effect = instrument
        .get_default_velocity()
        .unwrap_or(DEFAULT_VELOCITY);
    Field::number(NumberField {
        label: labels::MSG_DEFAULT_VELOCITY_LABEL,
        number: Some(in_effect),
        lowest: Some(MIN_VELOCITY),
        highest: Some(MAX_VELOCITY),
        start: DEFAULT_VELOCITY,
        ..NumberField::default()
    })
    .with_clear(&DEFAULT_VELOCITY.to_string())
}

/// How much an accented step adds to its velocity.
fn accent_field(instrument: &Instrument) -> Field {
    let accent = instrument.get_accent();
    Field::number(NumberField {
        label: labels::MSG_ACCENT_LABEL,
        number: Some(accent),
        lowest: Some(0),
        highest: Some(MOST_INSTRUMENT_ACCENT),
        start: DEFAULT_ACCENT,
        shown: Some(accent_shown(accent)),
        ..NumberField::default()
    })
    .with_clear(&accent_shown(DEFAULT_ACCENT))
}

/// The share of its velocity every note of the instrument plays at.
fn velocity_field(instrument: &Instrument) -> Field {
    let percent = instrument
        .get_written(InstrumentSetting::VELOCITY)
        .and_then(Data::as_i64);
    Field::number(NumberField {
        label: labels::MSG_VELOCITY_PERCENT_LABEL,
        number: percent,
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: UNCHANGED_PERCENT,
        shown: Some(percent_shown(percent.unwrap_or(UNCHANGED_PERCENT))),
        ..NumberField::default()
    })
    .with_clear(&percent_shown(UNCHANGED_PERCENT))
}

impl InstrumentEditor {
    /// The instrument's own settings, its Name among them, as the first tab, so that the tabs have the page's height.
    pub(super) fn settings_tab(&self, instrument: &Instrument, wiring: &mut Wiring) -> Tab {
        let default_velocity = Write::Setting(InstrumentSetting::DEFAULT_VELOCITY);
        let accent = Write::Setting(InstrumentSetting::ACCENT);
        let velocity = Write::Setting(InstrumentSetting::VELOCITY);
        let settings = vec![
            Field::name(&self.name),
            wiring.wired(default_velocity, default_velocity_field(instrument)),
            wiring.wired(accent, accent_field(instrument)),
            wiring.wired(velocity, velocity_field(instrument)),
        ];
        Tab::new(
            synths::MSG_SETTINGS_TAB,
            vec![TabColumn::new(None, settings)],
        )
    }
}

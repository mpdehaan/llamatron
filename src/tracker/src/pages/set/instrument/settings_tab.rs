// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Settings tab.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::defaults::DEFAULT_VELOCITY;
use llamatron_model::schema::tables::limits::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};
use llamatron_names::file_format::InstrumentSetting;
use llamatron_names::fill;
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_strings::{labels, marks, named, shown, synths};

use super::values::PERCENT_STRIDES;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::gauges::{bounded_gauge, strided_bounded_gauge, BoundedNumber};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

const MAX_INSTRUMENT_ACCENT: i64 = 127;
const DEFAULT_ACCENT: i64 = 0;

fn accent_text(accent: i64) -> String {
    named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())])
}

fn default_velocity_field(instrument: &Instrument) -> Field {
    let in_effect = instrument.default_velocity().unwrap_or(DEFAULT_VELOCITY);
    let velocity = BoundedNumber {
        number: in_effect,
        lowest: MIN_VELOCITY,
        highest: MAX_VELOCITY,
        value: &in_effect.to_string(),
        layout: GaugeLayout::Field,
    };
    bounded_gauge(labels::MSG_DEFAULT_VELOCITY_LABEL, &velocity)
        .with_clear(&DEFAULT_VELOCITY.to_string())
}

fn accent_field(instrument: &Instrument) -> Field {
    let accent = instrument.accent();
    let lift = BoundedNumber {
        number: accent,
        lowest: 0,
        highest: MAX_INSTRUMENT_ACCENT,
        value: &accent_text(accent),
        layout: GaugeLayout::Field,
    };
    bounded_gauge(labels::MSG_ACCENT_LABEL, &lift).with_clear(&accent_text(DEFAULT_ACCENT))
}

fn velocity_field(instrument: &Instrument) -> Field {
    let percent = instrument
        .stored_value(InstrumentSetting::VELOCITY)
        .and_then(Data::as_i64)
        .unwrap_or(UNCHANGED_PERCENT);
    let scaled = BoundedNumber {
        number: percent,
        lowest: MIN_VELOCITY_PERCENT,
        highest: MAX_VELOCITY_PERCENT,
        value: &shown::percent(percent),
        layout: GaugeLayout::Field,
    };
    strided_bounded_gauge(labels::MSG_VELOCITY_PERCENT_LABEL, &scaled, PERCENT_STRIDES)
        .with_clear(&shown::percent(UNCHANGED_PERCENT))
}

impl InstrumentEditor {
    /// The Settings tab: the Engine above two columns, the settings every instrument has and beside them what the
    /// Engine adds. An instrument used from another track has only its Engine and its Track.
    pub(super) fn settings_tab(
        instrument: &Instrument,
        engine: EngineSettings,
        wiring: &mut Wiring,
    ) -> Tab {
        let mut settings = Vec::new();
        if instrument.other_track().is_none() {
            let default_velocity = Write::Setting(InstrumentSetting::DEFAULT_VELOCITY);
            let accent = Write::Setting(InstrumentSetting::ACCENT);
            let velocity = Write::Setting(InstrumentSetting::VELOCITY);
            settings.extend([
                wiring.connected(default_velocity, default_velocity_field(instrument)),
                wiring.connected(accent, accent_field(instrument)),
                wiring.connected(velocity, velocity_field(instrument)),
            ]);
        }
        let mut columns = Vec::new();
        if !settings.is_empty() {
            columns.push(TabColumn::new(None, settings));
        }
        columns.push(engine.column);
        let mut tab = Tab::new(synths::MSG_INSTRUMENT_SETTINGS_TAB, columns);
        tab.top = vec![engine.field];
        tab
    }
}

/// The Engine field and the column of what the Engine adds, which the Settings tab holds.
pub(super) struct EngineSettings {
    pub(super) field: Field,
    pub(super) column: TabColumn,
}

// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp tab: the volume and the amp's settings.

use llamatron_model::schema::tables::limits::MAX_VOLUME_PERCENT;
use llamatron_names::spec;
use llamatron_strings::synths;

use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::gauges::gauge;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::widgets::controls::horizontal_gauge::{Growth, HorizontalGauge, GAUGE_CELLS};

impl InstrumentEditor {
    /// The instrument's Volume, a gauge dimming everything it plays, after its effects.
    pub(super) fn volume_field(sound: &Sound, wiring: &mut Wiring) -> Field {
        let volume = HorizontalGauge {
            number: sound.value(spec::VOLUME).as_i64().unwrap_or(0),
            lowest: 0,
            highest: MAX_VOLUME_PERCENT,
            cells: GAUGE_CELLS,
            unit: synths::MSG_SOUND_PERCENT_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        wiring.wired(
            Write::Sound(spec::VOLUME),
            gauge(synths::MSG_VOLUME_LABEL, &volume),
        )
    }

    /// The Amp tab: its type, then the instrument's Volume, then the Amp's own settings.
    pub(super) fn amp_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let top = vec![Self::type_field(sound, spec::AMP, wiring)];
        let mut fields = vec![Self::volume_field(sound, wiring)];
        fields.extend(Self::setting_fields(sound, spec::AMP, wiring));
        let mut tab = Tab::new(synths::MSG_AMP_TAB, vec![TabColumn::new(None, fields)]);
        tab.top = top;
        tab
    }
}

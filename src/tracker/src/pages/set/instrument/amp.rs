// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp tab.

use llamatron_core::editing::control::Growth;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::{AMP, VOLUME};
use llamatron_synthesis::synth::sound::settings::{self, MAX_VOLUME_PERCENT};

use super::voice_part_settings::VoicePlace;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::gauges::gauge;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::HorizontalGauge;

impl InstrumentEditor {
    pub(super) fn volume_field(sound: &Sound, wiring: &mut Wiring) -> Field {
        let volume = HorizontalGauge {
            number: sound.synth().get(&settings::VOLUME),
            lowest: 0,
            highest: MAX_VOLUME_PERCENT,
            unit: synths::MSG_SOUND_PERCENT_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        wiring.connected(Write::Sound(VOLUME), gauge(synths::MSG_VOLUME_LABEL, &volume))
    }

    /// The Amp tab: its type, the sound's Volume, and its type's settings as its object describes them, the
    /// low-pass gate's in the Amp's place among them.
    pub(super) fn amp_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let top = vec![Self::type_field(sound, AMP, wiring)];
        let mut fields = vec![Self::volume_field(sound, wiring)];
        if Self::is_edited(sound, VoicePlace::Part(AMP)) {
            fields.extend(self.edited_part_fields(app, wiring, VoicePlace::Part(AMP)));
        }
        let mut tab = FieldTab::new(synths::MSG_AMP_TAB, vec![TabColumn::new(None, fields)]);
        tab.top = top;
        tab
    }
}

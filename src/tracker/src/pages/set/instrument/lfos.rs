// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Modulators tab.

use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};

use super::reset::ResetTarget;
use super::voice_part_settings::{SoundItemRef, SoundOwner, VoicePlace};
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

impl InstrumentEditor {
    /// The Modulators tab: a boxed column for each slot, its type above the settings its type's object describes.
    pub(super) fn lfos_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let mut columns = Vec::new();
        for number in 1..=LFO_COUNT {
            let owner = SoundOwner::Instrument(self.name.clone());
            let slot = SoundItemRef::<ModulatorSlot>::new(owner, number, sound);
            let context = TargetContext { app, target: &slot };
            let reset = Some(ResetTarget::Slot(LFOS, number));
            let mut fields =
                vec![wiring.with_reset(reset, setting_field(MODULATOR.id(), &context))];
            let place = VoicePlace::Item { list: LFOS, number };
            if Self::is_edited(sound, place) {
                fields.extend(self.edited_part_fields(app, wiring, place));
            }
            let heading = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            let mut column = TabColumn::new(Some(&heading), fields);
            column.boxed = true;
            columns.push(column);
        }
        FieldTab::new(synths::MSG_LFOS_TAB, columns)
    }
}

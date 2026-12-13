// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp tab.

use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::AMP;
use llamatron_synthesis::synth::sound::settings::VOLUME;

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

impl InstrumentEditor {
    /// The Amp tab: its type, the sound's Volume, and its type's settings as its object describes them, the
    /// low-pass gate's in the Amp's place among them.
    pub(super) fn amp_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let top = self.type_fields(app, AMP, wiring);
        let mut fields = self.sound_fields(app, &[VOLUME.id()], wiring);
        if Self::is_edited(sound, VoicePlace::Part(AMP)) {
            fields.extend(self.edited_part_fields(app, wiring, VoicePlace::Part(AMP)));
        }
        let mut tab = FieldTab::new(synths::MSG_AMP_TAB, vec![TabColumn::new(None, fields)]);
        tab.top = top;
        tab
    }
}

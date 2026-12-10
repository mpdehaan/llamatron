// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Filter tab.

use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::SoundSetting;

use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;

impl InstrumentEditor {
    pub(super) fn filter_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let top = vec![Self::type_field(sound, SoundSetting::FILTER, wiring)];
        let mut tab = Tab::new(
            synths::MSG_FILTER_TAB,
            vec![TabColumn::new(None, Self::setting_fields(sound, SoundSetting::FILTER, wiring))],
        );
        tab.top = top;
        tab
    }
}

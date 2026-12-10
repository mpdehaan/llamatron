// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab.
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(app: &App, sound: &Sound, wiring: &mut Wiring) -> Tab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, wiring)];
        top.extend(Self::voices_field(sound, wiring));
        top.extend(Self::glide_fields(sound, wiring));
        let mut columns = Self::kit_columns(app, sound, wiring);
        columns.extend(Self::list_columns(sound, spec::OSCILLATORS, wiring));
        if let Some(laid_out) = Self::described_columns(sound, spec::OSCILLATORS, wiring) {
            columns.extend(laid_out);
            let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
            tab.top = top;
            return tab;
        }
        let own = Self::setting_fields(sound, spec::OSCILLATORS, wiring);
        if !own.is_empty() {
            columns
                .push(TabColumn::new(Some(&named_in(MSG_PART_HEADINGS, spec::OSCILLATORS)), own));
        }
        let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab
    }
}
